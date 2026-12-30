use crate::prelude::*;

impl<T> FromAutomerge for Box<T>
where
    T: FromAutomerge,
{
    fn load_prop<S: AutomergeRead>(store: &S, obj_id: &ObjId, prop: Prop) -> Result<Self> {
        Ok(Box::new(T::load_prop(store, obj_id, prop)?))
    }

    fn load_map<S: AutomergeRead>(store: &S, obj_id: &ObjId) -> Result<Self> {
        Ok(Box::new(T::load_map(store, obj_id)?))
    }
}

impl<T> ToAutomerge for Box<T>
where
    T: ToAutomerge,
{
    fn list_key(&self) -> Option<ListKey> {
        self.as_ref().list_key()
    }

    fn sync_map(&self, store: &mut AutomergeDoc, obj_id: &ObjId) -> Result<()> {
        self.as_ref().sync_map(store, obj_id)
    }

    fn insert_prop(&self, store: &mut AutomergeDoc, obj_id: &ObjId, prop: Prop) -> Result<()> {
        self.as_ref().insert_prop(store, obj_id, prop)
    }

    fn insert_into(&self, store: &mut AutomergeDoc, obj_id: &ObjId) -> Result<()> {
        self.as_ref().insert_into(store, obj_id)
    }

    fn put_prop(&self, store: &mut AutomergeDoc, obj_id: &ObjId, prop: Prop) -> Result<()> {
        self.as_ref().put_prop(store, obj_id, prop)
    }
}
