use eyre::Result;

use crate::prelude::*;

impl<T> FromAutomerge for Option<T>
where
    T: FromAutomerge,
{
    fn load_prop<S: AutomergeRead>(store: &S, obj_id: &ObjId, prop: Prop) -> Result<Self> {
        match store.get(obj_id, prop.clone())? {
            // There is a value in the store for the property so load using type
            Some(..) => Ok(Some(T::load_prop(store, obj_id, prop)?)),
            // There is no value in the store for the property so return None
            None => Ok(None),
        }
    }
}

impl<T> ToAutomerge for Option<T>
where
    T: ToAutomerge,
{
    fn list_key(&self) -> Option<ListKey> {
        self.as_ref().and_then(ToAutomerge::list_key)
    }

    fn write_field(
        &self,
        store: &mut AutomergeDoc,
        id: &ObjId,
        name: &str,
        mode: crate::map::WriteMode,
    ) -> Result<()> {
        match self {
            Some(value) => value.write_field(store, id, name, mode),
            None if matches!(mode, crate::map::WriteMode::Insert) => Ok(()),
            None => Ok(store.delete(id, name)?),
        }
    }

    fn insert_prop(&self, store: &mut AutomergeDoc, obj_id: &ObjId, prop: Prop) -> Result<()> {
        match self {
            // There is a value so insert it into the store
            Some(value) => value.insert_prop(store, obj_id, prop),
            // There is no value so do nothing
            None => Ok(()),
        }
    }

    fn put_prop(&self, store: &mut AutomergeDoc, obj_id: &ObjId, prop: Prop) -> Result<()> {
        match self {
            // There is a value so put it in the store
            Some(value) => value.put_prop(store, obj_id, prop),
            None => {
                // There is no value so remove it from the store
                store.delete(obj_id, prop)?;
                Ok(())
            }
        }
    }
}
