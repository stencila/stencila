#[cfg(feature = "automerge")]
use crate::Primitive;
#[cfg(feature = "automerge")]
use std::collections::HashSet;

#[cfg(feature = "automerge")]
use stencila_codec_automerge_trait::{
    AutomergeDoc, AutomergeRead, FromAutomerge, ToAutomerge,
    automerge::{ObjId, ObjType, Prop, Value, iter::MapRangeItem, transaction::Transactable},
};

use crate::{Object, prelude::*};

impl StripNode for Object {}

impl PatchNode for Object {}

#[cfg(feature = "automerge")]
impl FromAutomerge for Object {
    fn load_map<S: AutomergeRead>(store: &S, obj_id: &ObjId) -> Result<Self> {
        let mut map = Self::new();
        for MapRangeItem { key, .. } in store.map_range(obj_id, ..) {
            let node = Primitive::load_prop(store, obj_id, key.clone().into())?;
            map.insert(key.to_string(), node);
        }

        Ok(map)
    }
}

#[cfg(feature = "automerge")]
impl ToAutomerge for Object {
    fn sync_map(&self, store: &mut AutomergeDoc, obj_id: &ObjId) -> Result<()> {
        // Get all the keys for the map in the store
        let mut keys: HashSet<String> = store.keys(obj_id).collect();

        // Update values for keys that are in both map and store
        for (key, node) in self.iter() {
            node.put_prop(store, obj_id, key.into())?;
            keys.remove(key);
        }

        // Remove keys that are in the store but not in map
        for key in keys {
            store.delete(obj_id, key.as_str())?;
        }

        Ok(())
    }

    fn insert_prop(&self, store: &mut AutomergeDoc, obj_id: &ObjId, prop: Prop) -> Result<()> {
        // Create the new map in the store
        let prop_obj_id = match prop {
            Prop::Map(key) => store.put_object(obj_id, key, ObjType::Map)?,
            Prop::Seq(index) => store.insert_object(obj_id, index, ObjType::Map)?,
        };

        // Insert each key into that new map
        for (key, node) in self.iter() {
            node.insert_prop(store, &prop_obj_id, key.into())?;
        }

        Ok(())
    }

    fn put_prop(&self, store: &mut AutomergeDoc, obj_id: &ObjId, prop: Prop) -> Result<()> {
        // Get the existing object at the property
        let existing = store.get(obj_id, prop.clone())?;

        if let Some((Value::Object(ObjType::Map), prop_obj_id)) = existing {
            // Existing object is a map so sync it
            self.sync_map(store, &prop_obj_id)
        } else {
            // Remove any existing object of different type
            if existing.is_some() {
                store.delete(obj_id, prop.clone())?;
            }

            // Insert a new map object
            self.insert_prop(store, obj_id, prop)?;

            Ok(())
        }
    }
}

impl DomCodec for Object {
    fn to_dom(&self, context: &mut DomEncodeContext) {
        context.enter_elem("stencila-object");

        for (key, value) in self.iter() {
            context
                .enter_elem("stencila-object-item")
                .push_attr("key", key);
            value.to_dom(context);
            context.exit_elem();
        }

        context.exit_elem();
    }
}

impl HtmlAttribute for Object {}

impl HtmlCodec for Object {
    fn to_html(&self, context: &mut HtmlEncodeContext) {
        context.enter_elem("stencila-object");
        for (key, value) in self.iter() {
            context.enter_elem("stencila-object-item");
            context.push_attr("key", key);
            value.to_html(context);
            context.exit_elem();
        }
        context.exit_elem();
    }
}

impl JatsCodec for Object {
    fn to_jats(&self, context: &mut JatsEncodeContext) {
        context.push_text(self.to_text());
    }
}

impl LatexCodec for Object {
    fn to_latex(&self, context: &mut LatexEncodeContext) {
        context.str(&self.to_text());
    }
}

impl MarkdownCodec for Object {
    fn to_markdown(&self, context: &mut MarkdownEncodeContext) {
        context.push_str(&self.to_text());
    }
}

impl TextCodec for Object {
    fn to_text(&self) -> String {
        let mut text = String::new();

        for value in self.values() {
            if !text.is_empty() {
                text.push(' ');
            }

            let value_text = value.to_text();
            text.push_str(&value_text);
        }

        if !text.is_empty() {
            text.push(' ');
        }

        text
    }
}
