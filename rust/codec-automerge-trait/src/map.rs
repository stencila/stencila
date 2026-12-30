//! Shared Automerge map handling for derived ToAutomerge implementations.

use automerge::transaction::Transactable;
use eyre::Result;

use crate::{AutomergeDoc, AutomergeRead, ObjId, ObjType, Prop, Value};

/// A new map needs only present fields. An existing map must also reconcile
/// nested values and remove fields that are no longer present.
#[derive(Clone, Copy)]
pub enum WriteMode {
    Insert,
    Sync,
}

/// Only the field traversal varies between schema structs. Keep the map
/// operations shared, with one dynamic dispatch per child map.
pub trait WriteMap {
    fn write_fields(&self, store: &mut AutomergeDoc, id: &ObjId, mode: WriteMode) -> Result<()>;
}

/// Reuse a map only for updates. Inserting into a list must shift the
/// existing item at that index, even when it is itself a map.
pub fn write_map(
    node: &dyn WriteMap,
    store: &mut AutomergeDoc,
    parent: &ObjId,
    prop: Prop,
    mode: WriteMode,
) -> Result<()> {
    if matches!(mode, WriteMode::Sync) {
        match store.get(parent, prop.clone())? {
            Some((Value::Object(ObjType::Map), id)) => {
                return node.write_fields(store, &id, WriteMode::Sync);
            }
            Some(_) => store.delete(parent, prop.clone())?,
            None => {}
        }
    }
    let id = match prop {
        Prop::Map(key) => store.put_object(parent, key, ObjType::Map)?,
        Prop::Seq(index) => store.insert_object(parent, index, ObjType::Map)?,
    };
    node.write_fields(store, &id, WriteMode::Insert)
}
