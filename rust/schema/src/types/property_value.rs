// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

use super::primitive::Primitive;
use super::string::String;

/// A property-value pair.
#[skip_serializing_none]
#[derive(Debug, SmartDefault, Clone, PartialEq, Serialize, InspectNode, ProbeNode, StripNode, WalkNode, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[serde(rename_all = "camelCase")]
#[derive(DeserializeNode)]
#[derive(derive_more::Display)]
#[display("PropertyValue")]
pub struct PropertyValue {
    /// The type of this item.
    pub r#type: MustBe!("PropertyValue"),

    /// The identifier for this item.
    #[strip(metadata)]
    #[patch(format = "md", format = "smd", format = "myst", format = "qmd", format = "tiptap")]
    #[html(attr = "id")]
    #[jats(attr = "id")]
    pub id: Option<String>,

    /// A commonly used identifier for the characteristic represented by the property.
    #[serde(alias = "property-id", alias = "property_id")]
    pub property_id: Option<String>,

    /// The value of the property.
    pub value: Primitive,

    /// Non-core optional fields
    #[serde(flatten)]
    #[html(flatten)]
    #[jats(flatten)]
    pub options: Box<PropertyValueOptions>,

    /// A unique identifier for a node within a document
    #[serde(skip)]
    pub uid: NodeUid
}

/// Shares its fields and implementations with ThingOptions.
pub type PropertyValueOptions = super::thing::ThingOptions;

impl PropertyValue {
    const NICK: [u8; 3] = *b"prv";
    
    pub fn node_type(&self) -> NodeType {
        NodeType::PropertyValue
    }

    pub fn node_id(&self) -> NodeId {
        NodeId::new(&Self::NICK, &self.uid)
    }
    
    pub fn new(value: Primitive) -> Self {
        Self {
            value,
            ..Default::default()
        }
    }
}
