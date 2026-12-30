use stencila_codec_automerge_trait::{AutomergeRead, FromAutomerge, automerge::ObjId};

use crate::{PropertyValue, PropertyValueOrString, prelude::*};

impl FromAutomerge for PropertyValueOrString {
    fn load_str(value: &SmolStr) -> Result<Self> {
        Ok(PropertyValueOrString::String(value.to_string()))
    }

    fn load_map<S: AutomergeRead>(store: &S, obj: &ObjId) -> Result<Self> {
        Ok(PropertyValueOrString::PropertyValue(
            PropertyValue::load_map(store, obj)?,
        ))
    }
}
