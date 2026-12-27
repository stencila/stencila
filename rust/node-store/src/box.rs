use crate::prelude::*;

impl<T> ReadNode for Box<T>
where
    T: ReadNode,
{
    fn load_prop<S: ReadStore>(store: &S, obj_id: &ObjId, prop: Prop) -> Result<Self> {
        Ok(Box::new(T::load_prop(store, obj_id, prop)?))
    }

    fn load_map<S: ReadStore>(store: &S, obj_id: &ObjId) -> Result<Self> {
        Ok(Box::new(T::load_map(store, obj_id)?))
    }
}

impl<T> WriteNode for Box<T>
where
    T: WriteNode,
{
    fn list_key(&self) -> Option<ListKey> {
        self.as_ref().list_key()
    }

    fn sync_map(&self, store: &mut WriteStore, obj_id: &ObjId) -> Result<()> {
        self.as_ref().sync_map(store, obj_id)
    }

    fn insert_prop(&self, store: &mut WriteStore, obj_id: &ObjId, prop: Prop) -> Result<()> {
        self.as_ref().insert_prop(store, obj_id, prop)
    }

    fn insert_into(&self, store: &mut WriteStore, obj_id: &ObjId) -> Result<()> {
        self.as_ref().insert_into(store, obj_id)
    }

    fn put_prop(&self, store: &mut WriteStore, obj_id: &ObjId, prop: Prop) -> Result<()> {
        self.as_ref().put_prop(store, obj_id, prop)
    }
}
