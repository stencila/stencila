// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

use super::hint::Hint;
use super::integer::Integer;
use super::string::String;

/// A concise summary of the structure of an `Object`.
#[skip_serializing_none]
#[derive(Debug, SmartDefault, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[serde(rename_all = "camelCase")]
#[derive(derive_more::Display)]
#[display("ObjectHint")]
pub struct ObjectHint {
    /// The type of this item.
    pub r#type: MustBe!("ObjectHint"),

    /// The identifier for this item.
    #[strip(metadata)]
    #[patch(format = "md", format = "smd", format = "myst", format = "qmd", format = "tiptap")]
    #[html(attr = "id")]
    #[jats(attr = "id")]
    pub id: Option<String>,

    /// The number of entries in the object.
    pub length: Integer,

    /// The keys of the object's entries.
    #[serde(alias = "key")]
    #[serde(deserialize_with = "one_or_many")]
    pub keys: Vec<String>,

    /// Hints to the values of the object's entries.
    #[serde(alias = "value")]
    #[serde(deserialize_with = "one_or_many")]
    pub values: Vec<Hint>,

    /// A unique identifier for a node within a document
    #[serde(skip)]
    pub uid: NodeUid
}

impl ObjectHint {
    const NICK: [u8; 3] = *b"obh";
    
    pub fn node_type(&self) -> NodeType {
        NodeType::ObjectHint
    }

    pub fn node_id(&self) -> NodeId {
        NodeId::new(&Self::NICK, &self.uid)
    }
    
    pub fn new(length: Integer, keys: Vec<String>, values: Vec<Hint>) -> Self {
        Self {
            length,
            keys,
            values,
            ..Default::default()
        }
    }
}
