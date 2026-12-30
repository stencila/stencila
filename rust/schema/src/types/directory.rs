// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

use super::file_or_symbolic_link_or_directory::FileOrSymbolicLinkOrDirectory;
use super::string::String;

/// A directory on a file system.
#[skip_serializing_none]
#[derive(Debug, SmartDefault, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[serde(rename_all = "camelCase")]
#[derive(derive_more::Display)]
#[display("Directory")]
pub struct Directory {
    /// The type of this item.
    pub r#type: MustBe!("Directory"),

    /// The identifier for this item.
    #[strip(metadata)]
    #[patch(format = "md", format = "smd", format = "myst", format = "qmd", format = "tiptap")]
    #[html(attr = "id")]
    #[jats(attr = "id")]
    pub id: Option<String>,

    /// The name of the directory.
    pub name: String,

    /// The path (absolute or relative) of the file on the file system.
    pub path: String,

    /// The files, symbolic links, and other directories within this directory.
    #[serde(alias = "hasParts", alias = "part")]
    #[serde(default, deserialize_with = "option_one_or_many")]
    #[dom(elem = "div")]
    pub parts: Option<Vec<FileOrSymbolicLinkOrDirectory>>,

    /// A unique identifier for a node within a document
    #[serde(skip)]
    pub uid: NodeUid
}

impl Directory {
    const NICK: [u8; 3] = *b"dir";
    
    pub fn node_type(&self) -> NodeType {
        NodeType::Directory
    }

    pub fn node_id(&self) -> NodeId {
        NodeId::new(&Self::NICK, &self.uid)
    }
    
    pub fn new(name: String, path: String) -> Self {
        Self {
            name,
            path,
            ..Default::default()
        }
    }
}
