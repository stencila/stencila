// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

use super::integer::Integer;
use super::string::String;

/// A validator for string values.
#[skip_serializing_none]
#[derive(Debug, SmartDefault, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[serde(rename_all = "camelCase")]
#[derive(derive_more::Display)]
#[display("StringValidator")]
pub struct StringValidator {
    /// The type of this item.
    pub r#type: MustBe!("StringValidator"),

    /// The identifier for this item.
    #[strip(metadata)]
    #[patch(format = "md", format = "smd", format = "myst", format = "qmd", format = "tiptap")]
    #[html(attr = "id")]
    #[jats(attr = "id")]
    pub id: Option<String>,

    /// The minimum length for a string node.
    #[serde(alias = "min-length", alias = "min_length")]
    #[patch(format = "md", format = "smd", format = "myst", format = "ipynb", format = "qmd")]
    pub min_length: Option<Integer>,

    /// The maximum length for a string node.
    #[serde(alias = "max-length", alias = "max_length")]
    #[patch(format = "md", format = "smd", format = "myst", format = "ipynb", format = "qmd")]
    pub max_length: Option<Integer>,

    /// A regular expression that a string node must match.
    #[patch(format = "md", format = "smd", format = "myst", format = "ipynb", format = "qmd")]
    pub pattern: Option<String>,

    /// A unique identifier for a node within a document
    #[serde(skip)]
    pub uid: NodeUid
}

impl StringValidator {
    const NICK: [u8; 3] = *b"stv";
    
    pub fn node_type(&self) -> NodeType {
        NodeType::StringValidator
    }

    pub fn node_id(&self) -> NodeId {
        NodeId::new(&Self::NICK, &self.uid)
    }
    
    pub fn new() -> Self {
        Self {
            ..Default::default()
        }
    }
}
