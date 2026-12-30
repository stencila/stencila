use crate::prelude::*;

impl FromAutomerge for f64 {
    fn load_f64(value: &f64) -> Result<Self> {
        Ok(*value)
    }

    fn load_none() -> Result<Self> {
        Ok(Self::default())
    }
}

impl ToAutomerge for f64 {
    fn list_key(&self) -> Option<ListKey> {
        Some(ListKey::Number(self.to_bits()))
    }

    fn insert_prop(&self, store: &mut AutomergeDoc, obj_id: &ObjId, prop: Prop) -> Result<()> {
        match prop {
            Prop::Map(key) => store.put(obj_id, key, *self)?,
            Prop::Seq(index) => store.insert(obj_id, index, *self)?,
        };
        Ok(())
    }

    fn put_prop(&self, store: &mut AutomergeDoc, obj_id: &ObjId, prop: Prop) -> Result<()> {
        Ok(store.put(obj_id, prop, *self)?)
    }
}
