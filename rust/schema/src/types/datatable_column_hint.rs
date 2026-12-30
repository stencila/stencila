// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

use super::integer::Integer;
use super::primitive::Primitive;
use super::string::String;

/// A concise summary of the properties of a `DatatableColumn`.
#[skip_serializing_none]
#[derive(Debug, SmartDefault, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[serde(rename_all = "camelCase")]
#[derive(derive_more::Display)]
#[display("DatatableColumnHint")]
pub struct DatatableColumnHint {
    /// The type of this item.
    pub r#type: MustBe!("DatatableColumnHint"),

    /// The identifier for this item.
    #[strip(metadata)]
    #[patch(format = "md", format = "smd", format = "myst", format = "qmd", format = "tiptap")]
    #[html(attr = "id")]
    #[jats(attr = "id")]
    pub id: Option<String>,

    /// The name of the column.
    pub name: String,

    /// The type of items in the column.
    #[serde(alias = "item-type", alias = "item_type")]
    pub item_type: String,

    /// The minimum value in the column.
    pub minimum: Option<Primitive>,

    /// The maximum value in the column.
    pub maximum: Option<Primitive>,

    /// The number of `Null` values in the column.
    pub nulls: Option<Integer>,

    /// A unique identifier for a node within a document
    #[serde(skip)]
    pub uid: NodeUid
}

impl DatatableColumnHint {
    const NICK: [u8; 3] = *b"dch";
    
    pub fn node_type(&self) -> NodeType {
        NodeType::DatatableColumnHint
    }

    pub fn node_id(&self) -> NodeId {
        NodeId::new(&Self::NICK, &self.uid)
    }
    
    pub fn new(name: String, item_type: String) -> Self {
        Self {
            name,
            item_type,
            ..Default::default()
        }
    }
}
