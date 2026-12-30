#[cfg(feature = "automerge")]
use stencila_codec_automerge_trait::{
    AutomergeDoc, FromAutomerge, ListKey, ToAutomerge,
    automerge::{ObjId, Prop, ScalarValue, transaction::Transactable},
};

use crate::{Null, prelude::*};

impl StripNode for Null {}

impl PatchNode for Null {}

#[cfg(feature = "automerge")]
impl FromAutomerge for Null {
    fn load_null() -> Result<Self> {
        Ok(Self {})
    }
}

#[cfg(feature = "automerge")]
impl ToAutomerge for Null {
    fn list_key(&self) -> Option<ListKey> {
        Some(ListKey::Null)
    }

    fn insert_prop(&self, store: &mut AutomergeDoc, obj_id: &ObjId, prop: Prop) -> Result<()> {
        match prop {
            Prop::Map(key) => store.put(obj_id, key, ScalarValue::Null)?,
            Prop::Seq(index) => store.insert(obj_id, index, ScalarValue::Null)?,
        };
        Ok(())
    }

    fn put_prop(&self, store: &mut AutomergeDoc, obj_id: &ObjId, prop: Prop) -> Result<()> {
        Ok(store.put(obj_id, prop, ScalarValue::Null)?)
    }
}

impl DomCodec for Null {
    fn to_dom(&self, context: &mut DomEncodeContext) {
        context
            .enter_elem("stencila-null")
            .push_text("null")
            .exit_elem();
    }
}

impl HtmlAttribute for Null {}

impl HtmlCodec for Null {
    fn to_html(&self, context: &mut HtmlEncodeContext) {
        context.enter_elem("stencila-null");
        context.push_text("null");
        context.exit_elem();
    }
}

impl JatsCodec for Null {
    fn to_jats(&self, context: &mut JatsEncodeContext) {
        context.push_text(self.to_text());
    }
}

impl LatexCodec for Null {
    fn to_latex(&self, context: &mut LatexEncodeContext) {
        context.str(&self.to_text());
    }
}

impl MarkdownCodec for Null {
    fn to_markdown(&self, context: &mut MarkdownEncodeContext) {
        context.push_str(&self.to_text());
    }
}

impl TextCodec for Null {
    fn to_text(&self) -> String {
        self.to_string()
    }
}
