use automerge::{ScalarValueRef, ValueRef, iter::ListRangeItem};
use eyre::Result;
use similar::{Algorithm, capture_diff_slices};
use smol_str::SmolStr;

use crate::prelude::*;

/// The common identity of a stored list item and its in-memory counterpart.
#[derive(Debug, PartialEq, Eq, Hash)]
pub enum ListKey {
    Object(ObjId),
    Null,
    Boolean(bool),
    Integer(i64),
    UnsignedInteger(u64),
    /// The bit representation of a floating-point value.
    Number(u64),
    String(SmolStr),
}

impl ListKey {
    fn from_item(item: ListRangeItem<'_>) -> Option<Self> {
        Some(match item.value {
            ValueRef::Object(_) => Self::Object(item.id()),
            ValueRef::Scalar(value) => match value {
                ScalarValueRef::Null => Self::Null,
                ScalarValueRef::Boolean(value) => Self::Boolean(value),
                ScalarValueRef::Int(value) => Self::Integer(value),
                ScalarValueRef::Uint(value) => Self::UnsignedInteger(value),
                ScalarValueRef::F64(value) => Self::Number(value.to_bits()),
                ScalarValueRef::Str(value) => Self::String(value.as_ref().into()),
                _ => return None,
            },
        })
    }
}

impl<T> FromAutomerge for Vec<T>
where
    T: FromAutomerge + std::fmt::Display,
{
    fn load_list<S: AutomergeRead>(store: &S, obj: &ObjId) -> Result<Self> {
        // Load the items into a new vec
        let mut vec = Vec::new();
        for ListRangeItem { index, .. } in store.list_range(obj, ..) {
            let node = T::load_prop(store, obj, index.into())?;
            vec.push(node);
        }

        Ok(vec)
    }

    fn load_none() -> Result<Self> {
        Ok(Self::default())
    }
}

impl<T> ToAutomerge for Vec<T>
where
    T: ToAutomerge + std::fmt::Debug,
{
    fn insert_prop(&self, store: &mut AutomergeDoc, obj_id: &ObjId, prop: Prop) -> Result<()> {
        // Create the new list in the store
        let prop_obj_id = match prop {
            Prop::Map(key) => store.put_object(obj_id, key, ObjType::List)?,
            Prop::Seq(index) => store.insert_object(obj_id, index, ObjType::List)?,
        };

        // Insert each item into that new list
        for (index, node) in self.iter().enumerate() {
            node.insert_prop(store, &prop_obj_id, index.into())?;
        }

        Ok(())
    }

    fn put_prop(&self, store: &mut AutomergeDoc, obj_id: &ObjId, prop: Prop) -> Result<()> {
        // Get the existing object at the property
        let existing = store.get(obj_id, prop.clone())?;

        if let Some((Value::Object(ObjType::List), prop_obj_id)) = existing {
            let old = store
                .list_range(&prop_obj_id, ..)
                .map(ListKey::from_item)
                .collect::<Vec<_>>();
            let new = self.iter().map(ToAutomerge::list_key).collect::<Vec<_>>();
            for op in capture_diff_slices(Algorithm::Patience, &old, &new) {
                // Earlier edits have already shifted this range to its new index.
                let (_, before, after) = op.as_tag_tuple();
                for (offset, node) in self[after.clone()].iter().enumerate() {
                    let prop = Prop::Seq(after.start + offset);
                    if offset < before.len() {
                        // Matching IDs may still have changes inside the object.
                        node.put_prop(store, &prop_obj_id, prop)?;
                    } else {
                        node.insert_prop(store, &prop_obj_id, prop)?;
                    }
                }
                for index in (after.end..after.start + before.len()).rev() {
                    store.delete(&prop_obj_id, index)?;
                }
            }
        } else {
            if existing.is_some() {
                store.delete(obj_id, prop.clone())?;
            }
            self.insert_prop(store, obj_id, prop)?;
        }

        Ok(())
    }
}
