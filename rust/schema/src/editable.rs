use std::{ops::Range, time::Duration};

use similar::{Algorithm, DiffTag, TextDiff, TextDiffConfig};

use crate::prelude::*;
use stencila_node_store::{
    ReadStore, WriteStore,
    automerge::{ObjId, ObjType, Value, transaction::Transactable},
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TextOp {
    Insert(usize, String),
    Delete(Range<usize>),
    Replace(Range<usize>, String),
}

pub(crate) fn similarity(old: &str, other: &str) -> f32 {
    if old == other {
        return 1.0;
    }
    TextDiffConfig::default()
        .algorithm(Algorithm::Patience)
        .timeout(Duration::from_secs(1))
        .diff_chars(old, other)
        .ratio()
        .max(0.00001)
}

pub(crate) fn diff(old: &str, other: &str, context: &mut PatchContext) -> Result<()> {
    if old == other {
        return Ok(());
    }
    // Calculate diff operations
    let diff = TextDiff::configure()
        .algorithm(Algorithm::Patience)
        .timeout(Duration::from_secs(1))
        .diff_chars(old, other);

    // Convert them to `TextOp`s
    let mut ops = Vec::new();
    let mut pos = 0usize;
    for op in diff.ops() {
        match op.tag() {
            DiffTag::Insert => {
                let value = other
                    .chars()
                    .skip(op.new_range().start)
                    .take(op.new_range().len())
                    .collect();
                ops.push(TextOp::Insert(pos, value));
            }
            DiffTag::Delete => {
                let end = pos + op.old_range().len();
                ops.push(TextOp::Delete(pos..end));
            }
            DiffTag::Replace => {
                let end = pos + op.old_range().len();
                let value = other
                    .chars()
                    .skip(op.new_range().start)
                    .take(op.new_range().len())
                    .collect();
                ops.push(TextOp::Replace(pos..end, value));
            }
            DiffTag::Equal => {}
        }
        pos += op.new_range().len();
    }

    context.op_apply(ops);
    Ok(())
}

fn offset(text: &str, index: usize) -> Result<usize> {
    text.char_indices()
        .map(|(index, _)| index)
        .chain([text.len()])
        .nth(index)
        .ok_or_else(|| eyre::eyre!("Text offset {index} out of bounds"))
}

pub(crate) fn apply(text: &mut String, path: &NodePath, op: PatchOp) -> Result<()> {
    if !path.is_empty() {
        bail!("Invalid text path {path:?}");
    }
    match op {
        PatchOp::Set(
            PatchValue::String(value) | PatchValue::Json(serde_json::Value::String(value)),
        ) => *text = value,
        PatchOp::Apply(ops) => {
            for op in ops {
                let (range, value) = match op {
                    TextOp::Insert(pos, value) => (pos..pos, value),
                    TextOp::Delete(range) => (range, String::new()),
                    TextOp::Replace(range, value) => (range, value),
                };
                if range.start > range.end {
                    bail!("Invalid text range");
                }
                text.replace_range(offset(text, range.start)?..offset(text, range.end)?, &value);
            }
        }
        _ => bail!("Invalid operation for editable text"),
    }
    Ok(())
}

pub(crate) fn read<S: ReadStore>(store: &S, obj: &ObjId, key: &str) -> Result<String> {
    match store.get(obj, key)? {
        Some((Value::Object(ObjType::Text), id)) => Ok(store.text(&id)?),
        Some((Value::Scalar(value), _)) => value
            .to_str()
            .map(str::to_owned)
            .ok_or_else(|| eyre::eyre!("Expected string for {key}")),
        _ => bail!("Expected text for {key}"),
    }
}

pub(crate) fn write(text: &str, store: &mut WriteStore, obj: &ObjId, key: &str) -> Result<()> {
    if let Some((Value::Object(ObjType::Text), id)) = store.get(obj, key)? {
        store.update_text(&id, text)?;
    } else {
        let id = store.put_object(obj, key, ObjType::Text)?;
        store.splice_text(id, 0, 0, text)?;
    }
    Ok(())
}
