//! Share vector alignment, edit planning and operation dispatch across element
//! types. Only the adapters that access individual elements depend on T.

use std::{collections::HashMap, ops::Range};

use eyre::{Result, bail};
use stencila_node_path::{NodePath, NodeSlot};

use super::{PatchContext, PatchNode, PatchOp, PatchValue, fields::PatchTarget};
use crate::replicate;

/// Operations on the old and new slices needed by the alignment planner.
pub(super) trait Elements {
    fn alignment(&self, old: usize, new: usize, context: &mut PatchContext) -> Result<f32>;
    fn similarity(&self, old: usize, new: usize, context: &mut PatchContext) -> Result<f32>;
    fn value(&self, new: usize) -> Result<PatchValue>;
    fn diff(&self, old: usize, new: usize, context: &mut PatchContext) -> Result<()>;
}

impl<T: PatchNode> Elements for (&[T], &[T]) {
    fn alignment(&self, old: usize, new: usize, context: &mut PatchContext) -> Result<f32> {
        let (a, b) = (&self.0[old], &self.1[new]);
        let score = a.alignment(b, context)?;
        // Off-position content matches should not outrank edits that add an ID
        // in place. Keep exact ID matches and same-position matches at 1.0.
        if score == a.maximum_similarity()
            && old != new
            && a.alignment_has_identity(b, context)?
            && !a.alignment_is_identity(b, context)?
        {
            return Ok((score - a.minimum_similarity()).max(a.minimum_similarity()));
        }
        Ok(score)
    }

    fn similarity(&self, old: usize, new: usize, context: &mut PatchContext) -> Result<f32> {
        self.0[old].similarity(&self.1[new], context)
    }

    fn value(&self, new: usize) -> Result<PatchValue> {
        self.1[new].to_value()
    }

    fn diff(&self, old: usize, new: usize, context: &mut PatchContext) -> Result<()> {
        self.0[old].diff(&self.1[new], context)
    }
}

struct Pair {
    old: usize,
    new: usize,
    score: f32,
}

// Start just after the last exact match, then alternate left and right.
fn nearby(start: usize, len: usize) -> impl Iterator<Item = usize> {
    let mut left = start;
    let mut right = start;
    std::iter::successors(Some(start), move |_| {
        if left > 0 && (start - left <= right - start || right == len - 1) {
            left -= 1;
            Some(left)
        } else if right < len - 1 {
            right += 1;
            Some(right)
        } else {
            None
        }
    })
}

pub(super) fn diff(
    items: &dyn Elements,
    old_len: usize,
    new_len: usize,
    context: &mut PatchContext,
) -> Result<()> {
    if new_len == 0 {
        if old_len != 0 {
            context.op_clear();
        }
        return Ok(());
    }
    if old_len == 0 {
        return append(items, 0..new_len, context);
    }

    let count = old_len.min(new_len);
    let mut candidates = Vec::with_capacity(count);
    let mut matched = vec![false; new_len];
    let mut last = 0;
    let mut perfect = 0;
    for old in 0..old_len {
        let start = if old == 0 {
            0
        } else {
            (last + 1).min(new_len - 1)
        };
        for new in nearby(start, new_len) {
            if matched[new] {
                continue;
            }
            let score = items.alignment(old, new, context)?;
            candidates.push(Pair { old, new, score });
            if score == 1.0 {
                matched[new] = true;
                last = new;
                perfect += 1;
                break;
            }
        }
        if perfect == count {
            break;
        }
    }

    // Even exact matches need a diff: two nodes with the same ID may have
    // different content. In-place matches need no sorting or edit planning.
    if old_len == new_len && perfect == count && candidates.len() == count {
        for i in 0..count {
            context.within_index(i, |context| items.diff(i, i, context))?;
        }
        return Ok(());
    }

    // When all pairs are equally good (e.g. disjoint sets of atoms),
    // the distance tie breaker picks the diagonal. Avoid sorting the entire
    // matrix. With no perfect matches we examined every possible pair.
    if perfect == 0 && candidates.iter().all(|p| p.score == candidates[0].score) {
        candidates.retain(|p| p.old == p.new);
    } else {
        // The final two tie breakers uniquely order the pairs, so an in-place
        // unstable sort produces the same choices as a stable sort.
        candidates.sort_unstable_by(|a, b| {
            b.score
                .total_cmp(&a.score)
                .then_with(|| a.old.abs_diff(a.new).cmp(&b.old.abs_diff(b.new)))
                .then_with(|| a.old.cmp(&b.old))
                .then_with(|| a.new.cmp(&b.new))
        });
    }
    matched.fill(false);
    let mut targets = vec![None; old_len];
    let mut pairs = Vec::with_capacity(count);
    for pair in candidates {
        if targets[pair.old].is_none() && !matched[pair.new] {
            targets[pair.old] = Some(pair.new);
            matched[pair.new] = true;
            pairs.push(pair);
            if pairs.len() == count {
                break;
            }
        }
    }
    debug_assert_eq!(pairs.len(), count);

    if new_len > old_len {
        extend(items, old_len, &matched, context)?;
    } else if old_len > new_len {
        context.op_remove((0..old_len).filter(|&i| targets[i].is_none()).collect());
    }

    // After inserts, copies or removals the surviving originals occupy the
    // matched slots in their original order. New elements are already in place.
    if !targets.iter().flatten().is_sorted() {
        let mut order = (0..new_len).collect::<Vec<_>>();
        let slots = order
            .iter_mut()
            .zip(matched)
            .filter_map(|(slot, used)| used.then_some(slot));
        for (slot, target) in slots.zip(targets.into_iter().flatten()) {
            *slot = target;
        }
        context.op_move(plan_moves(&mut order, &pairs));
    }

    let mut replace = Vec::new();
    for Pair { old, new, score } in pairs {
        if score == 0.0 {
            replace.push((new, items.value(new)?));
        } else {
            context.within_index(new, |context| items.diff(old, new, context))?;
        }
    }
    if !replace.is_empty() {
        context.op_replace(replace);
    }
    Ok(())
}

fn append(items: &dyn Elements, range: Range<usize>, context: &mut PatchContext) -> Result<()> {
    if range.len() == 1 {
        context.op_push(items.value(range.start)?);
    } else {
        context.op_append(range.map(|i| items.value(i)).collect::<Result<_>>()?);
    }
    Ok(())
}

fn extend(
    items: &dyn Elements,
    old_len: usize,
    matched: &[bool],
    context: &mut PatchContext,
) -> Result<()> {
    const COPY_SIMILARITY: f32 = 0.95;
    let mut insert = Vec::new();
    let mut copy = HashMap::<usize, Vec<usize>>::new();
    let mut copied = Vec::new();
    'destinations: for (new, &used) in matched.iter().enumerate() {
        if used {
            continue;
        }
        for old in 0..old_len {
            if items.similarity(old, new, context)? >= COPY_SIMILARITY {
                // Copy runs before Insert, so subtract the earlier insertions.
                copy.entry(old).or_default().push(new - insert.len());
                copied.push((old, new));
                continue 'destinations;
            }
        }
        insert.push(new);
    }
    if copy.is_empty() && insert.first() == Some(&old_len) {
        return append(items, old_len..matched.len(), context);
    }
    if !copy.is_empty() {
        context.op_copy(copy);
    }
    if !insert.is_empty() {
        context.op_insert(
            insert
                .into_iter()
                .map(|i| Ok((i, items.value(i)?)))
                .collect::<Result<_>>()?,
        );
    }
    for (old, new) in copied {
        context.within_index(new, |context| items.diff(old, new, context))?;
    }
    Ok(())
}

// order[current] is the item's destination. Track its inverse as moves
// shift intervening items, including ones that were previously in place.
fn plan_moves(order: &mut [usize], pairs: &[Pair]) -> Vec<(usize, usize)> {
    let mut positions = vec![0; order.len()];
    for (index, &target) in order.iter().enumerate() {
        positions[target] = index;
    }
    let mut moves = Vec::new();
    // Preserve similarity-priority moves, then settle any displaced items
    // from left to right so each final move leaves the prefix intact.
    for to in pairs.iter().map(|pair| pair.new).chain(0..order.len()) {
        let from = positions[to];
        if from == to {
            continue;
        }
        moves.push((from, to));
        move_item(order, from, to);
        for i in from.min(to)..=from.max(to) {
            positions[order[i]] = i;
        }
    }
    moves
}

fn move_item<T>(items: &mut [T], from: usize, to: usize) {
    if from < to {
        items[from..=to].rotate_left(1);
    } else if from > to {
        items[to..=from].rotate_right(1);
    }
}

/// Typed mutations used by the shared dispatcher after checking indices.
pub(super) trait Edit {
    fn len(&self) -> usize;
    fn child(&mut self, index: usize) -> Option<&mut dyn PatchTarget>;
    fn insert_value(
        &mut self,
        index: usize,
        value: PatchValue,
        context: &mut PatchContext,
    ) -> Result<()>;
    fn append_values(&mut self, values: Vec<PatchValue>, context: &mut PatchContext) -> Result<()>;
    fn replace(
        &mut self,
        index: usize,
        value: PatchValue,
        context: &mut PatchContext,
    ) -> Result<()>;
    fn wrap(
        &mut self,
        range: Range<usize>,
        value: PatchValue,
        context: &mut PatchContext,
    ) -> Result<Vec<PatchValue>>;
    fn move_item(&mut self, from: usize, to: usize);
    fn copy_items(&mut self, copies: &[(usize, usize)]) -> Result<()>;
    fn remove_items(&mut self, indices: &[usize]);
    fn clear(&mut self);
}

fn authored<T: PatchNode>(value: PatchValue, context: &mut PatchContext) -> Result<T> {
    let mut item = T::from_value(value)?;
    item.authorship(context)?;
    Ok(item)
}

impl<T: PatchNode> Edit for Vec<T> {
    fn len(&self) -> usize {
        self.len()
    }

    fn child(&mut self, index: usize) -> Option<&mut dyn PatchTarget> {
        self.get_mut(index).map(|v| v as &mut dyn PatchTarget)
    }

    fn insert_value(
        &mut self,
        index: usize,
        value: PatchValue,
        context: &mut PatchContext,
    ) -> Result<()> {
        self.insert(index, authored(value, context)?);
        Ok(())
    }

    fn append_values(&mut self, values: Vec<PatchValue>, context: &mut PatchContext) -> Result<()> {
        let start = self.len();
        self.reserve(values.len());
        for value in values {
            match authored(value, context) {
                Ok(item) => self.push(item),
                Err(error) => {
                    self.truncate(start);
                    return Err(error);
                }
            }
        }
        Ok(())
    }

    fn replace(
        &mut self,
        index: usize,
        value: PatchValue,
        context: &mut PatchContext,
    ) -> Result<()> {
        self[index] = authored(value, context)?;
        Ok(())
    }

    fn wrap(
        &mut self,
        range: Range<usize>,
        value: PatchValue,
        context: &mut PatchContext,
    ) -> Result<Vec<PatchValue>> {
        let wrapper = authored(value, context)?;
        let mut existing = Vec::with_capacity(range.len());
        for item in &self[range.clone()] {
            existing.push(item.to_value()?);
        }
        if range.is_empty() {
            self.insert(range.start, wrapper);
        } else {
            self[range.start] = wrapper;
            self.drain(range.start + 1..range.end);
        }
        Ok(existing)
    }

    fn move_item(&mut self, from: usize, to: usize) {
        move_item(self, from, to);
    }

    fn copy_items(&mut self, copies: &[(usize, usize)]) -> Result<()> {
        // Read every source before inserting anything. Earlier insertions can
        // shift later sources and HashMap iteration order is unspecified.
        let mut replicas = Vec::with_capacity(copies.len());
        for &(from, _) in copies {
            replicas.push(replicate(&self[from])?);
        }
        self.reserve(copies.len());
        for ((_, to), replica) in copies.iter().zip(replicas) {
            self.insert((*to).min(self.len()), replica);
        }
        Ok(())
    }

    fn remove_items(&mut self, indices: &[usize]) {
        let mut remove = indices.iter().copied().peekable();
        let mut i = 0;
        self.retain(|_| {
            let keep = remove.next_if_eq(&i).is_none();
            i += 1;
            keep
        });
    }

    fn clear(&mut self) {
        self.clear()
    }
}

pub(super) fn apply(
    items: &mut dyn Edit,
    path: &mut NodePath,
    op: PatchOp,
    context: &mut PatchContext,
) -> Result<()> {
    if let Some(slot) = path.pop_front() {
        let NodeSlot::Index(index) = slot else {
            bail!("Invalid slot for Vec: {slot:?}")
        };
        let Some(child) = items.child(index) else {
            bail!("Invalid index for Vec: {index}")
        };
        context.enter_index(index);
        let result = child.apply_op(path, op, context);
        context.exit_index();
        return result;
    }

    let len = items.len();
    let check = |index: usize| -> Result<()> {
        if index >= len {
            bail!("Invalid index for Vec: {index}")
        }
        Ok(())
    };
    match op {
        PatchOp::Insert(values) => {
            for (index, value) in values {
                if index > items.len() {
                    bail!("Invalid index for Vec: {index}")
                }
                items.insert_value(index, value, context)?;
            }
        }
        PatchOp::Wrap((range, value, property)) => {
            let start = range.start;
            check(start)?;
            if range.end < start || range.end > len {
                bail!("Invalid range for Vec: {range:?}")
            }
            let existing = items.wrap(range, value, context)?;
            let mut path = context.path();
            path.push_back(NodeSlot::Index(start));
            path.push_back(NodeSlot::Property(property));
            context.op_additional(path, PatchOp::Append(existing));
        }
        PatchOp::Push(value) => items.insert_value(len, value, context)?,
        PatchOp::Append(values) => items.append_values(values, context)?,
        PatchOp::Replace(values) => {
            for (index, value) in values {
                check(index)?;
                items.replace(index, value, context)?;
            }
        }
        PatchOp::Move(indices) => {
            for (from, to) in indices {
                check(from)?;
                check(to)?;
                items.move_item(from, to);
            }
        }
        PatchOp::Copy(indices) => {
            let mut copies = Vec::new();
            for (from, tos) in indices {
                check(from)?;
                copies.extend(tos.into_iter().map(|to| (from, to)));
            }
            copies.sort_unstable_by_key(|&(from, to)| (to, from));
            items.copy_items(&copies)?;
        }
        PatchOp::Remove(mut indices) => {
            indices.sort_unstable();
            indices.dedup();
            items.remove_items(&indices);
        }
        PatchOp::Clear => items.clear(),
        _ => bail!("Invalid op for Vec: {op:?}"),
    }
    Ok(())
}
