use stencila_node_store::{ReadNode, ReadStore, automerge::ObjId};

use crate::{ThingVariant, ThingVariantOrString, prelude::*};

// Automerge stores the scalar or concrete node directly, without a tag
// for either of the two enclosing unions.
impl ReadNode for ThingVariantOrString {
    fn load_str(value: &SmolStr) -> Result<Self> {
        Ok(Self::String(value.to_string()))
    }

    fn load_map<S: ReadStore>(store: &S, obj: &ObjId) -> Result<Self> {
        Ok(Self::ThingVariant(ThingVariant::load_map(store, obj)?))
    }
}
