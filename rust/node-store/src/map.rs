//! Shared Automerge map handling for derived WriteNode implementations.

use automerge::transaction::Transactable;
use eyre::Result;

use crate::{ObjId, ObjType, Prop, ReadStore, Value, WriteStore};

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
    fn write_fields(&self, store: &mut WriteStore, id: &ObjId, mode: WriteMode) -> Result<()>;
}

pub fn insert_map(
    node: &dyn WriteMap,
    store: &mut WriteStore,
    parent: &ObjId,
    prop: Prop,
) -> Result<()> {
    let id = match prop {
        Prop::Map(key) => store.put_object(parent, key, ObjType::Map)?,
        Prop::Seq(index) => store.insert_object(parent, index, ObjType::Map)?,
    };
    node.write_fields(store, &id, WriteMode::Insert)
}

pub fn put_map(
    node: &dyn WriteMap,
    store: &mut WriteStore,
    parent: &ObjId,
    prop: Prop,
) -> Result<()> {
    match store.get(parent, prop.clone())? {
        Some((Value::Object(ObjType::Map), id)) => {
            return node.write_fields(store, &id, WriteMode::Sync);
        }
        Some(_) => store.delete(parent, prop.clone())?,
        None => {}
    }
    insert_map(node, store, parent, prop)
}
