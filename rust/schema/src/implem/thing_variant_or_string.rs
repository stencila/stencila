use stencila_codec_automerge_trait::{AutomergeRead, FromAutomerge, automerge::ObjId};

use crate::{ThingVariant, ThingVariantOrString, prelude::*};

// Automerge stores the scalar or concrete node directly, without a tag
// for either of the two enclosing unions.
impl FromAutomerge for ThingVariantOrString {
    fn load_str(value: &SmolStr) -> Result<Self> {
        Ok(Self::String(value.to_string()))
    }

    fn load_map<S: AutomergeRead>(store: &S, obj: &ObjId) -> Result<Self> {
        Ok(Self::ThingVariant(ThingVariant::load_map(store, obj)?))
    }
}
