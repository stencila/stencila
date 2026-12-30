// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

use super::string::String;
use super::unsigned_integer::UnsignedInteger;

/// A location within source code.
#[skip_serializing_none]
#[derive(Debug, SmartDefault, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[serde(rename_all = "camelCase")]
#[derive(derive_more::Display)]
#[display("CodeLocation")]
pub struct CodeLocation {
    /// The type of this item.
    pub r#type: MustBe!("CodeLocation"),

    /// The identifier for this item.
    #[strip(metadata)]
    #[patch(format = "md", format = "smd", format = "myst", format = "qmd", format = "tiptap")]
    #[html(attr = "id")]
    #[jats(attr = "id")]
    pub id: Option<String>,

    /// The source of the code, a file path, label or URL.
    pub source: Option<String>,

    /// The 0-based index if the first line on which the error occurred.
    #[serde(alias = "start-line", alias = "start_line")]
    pub start_line: Option<UnsignedInteger>,

    /// The 0-based index if the first column on which the error occurred.
    #[serde(alias = "start-column", alias = "start_column")]
    pub start_column: Option<UnsignedInteger>,

    /// The 0-based index if the last line on which the error occurred.
    #[serde(alias = "end-line", alias = "end_line")]
    pub end_line: Option<UnsignedInteger>,

    /// The 0-based index if the last column on which the error occurred.
    #[serde(alias = "end-column", alias = "end_column")]
    pub end_column: Option<UnsignedInteger>,

    /// A unique identifier for a node within a document
    #[serde(skip)]
    pub uid: NodeUid
}

impl CodeLocation {
    const NICK: [u8; 3] = *b"cdl";
    
    pub fn node_type(&self) -> NodeType {
        NodeType::CodeLocation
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
