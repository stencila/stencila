// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

use super::block::Block;
use super::boolean::Boolean;
use super::label_type::LabelType;
use super::string::String;

/// An island of content in a document.
#[skip_serializing_none]
#[derive(Debug, SmartDefault, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, PatchNode, DomCodec, HtmlCodec, JatsCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "proptest", derive(Arbitrary))]
#[derive(derive_more::Display)]
#[display("Island")]
pub struct Island {
    /// The type of this item.
    #[cfg_attr(feature = "proptest", proptest(value = "Default::default()"))]
    pub r#type: MustBe!("Island"),

    /// The identifier for this item.
    #[strip(metadata)]
    #[patch(format = "md", format = "smd", format = "myst", format = "qmd", format = "tiptap")]
    #[cfg_attr(feature = "proptest", proptest(value = "None"))]
    #[html(attr = "id")]
    #[jats(attr = "id")]
    pub id: Option<String>,

    /// Whether the identifier should be automatically updated.
    #[serde(alias = "id-automatically", alias = "id_automatically")]
    #[patch(format = "md", format = "smd", format = "myst", format = "ipynb", format = "qmd", format = "latex", format = "tiptap")]
    #[cfg_attr(feature = "proptest", proptest(value = "None"))]
    pub id_automatically: Option<Boolean>,

    /// A short label for the node.
    #[patch(format = "md", format = "smd", format = "myst", format = "ipynb", format = "qmd", format = "latex", format = "tiptap")]
    #[cfg_attr(feature = "proptest-min", proptest(value = r#"None"#))]
    #[cfg_attr(feature = "proptest-low", proptest(strategy = r#"option::of(r"[a-zA-Z0-9]+")"#))]
    #[cfg_attr(feature = "proptest-high", proptest(strategy = r#"option::of(r"[a-zA-Z0-9]+")"#))]
    #[cfg_attr(feature = "proptest-max", proptest(strategy = r#"option::of(String::arbitrary())"#))]
    #[jats(elem = "label")]
    pub label: Option<String>,

    /// Whether the label should be automatically updated.
    #[serde(alias = "label-automatically", alias = "label_automatically")]
    #[patch(format = "md", format = "smd", format = "myst", format = "ipynb", format = "qmd", format = "latex", format = "tiptap")]
    #[cfg_attr(feature = "proptest", proptest(value = "None"))]
    pub label_automatically: Option<Boolean>,

    /// The content within the section.
    #[serde(deserialize_with = "one_or_many")]
    #[walk]
    #[patch(format = "all")]
    #[cfg_attr(feature = "proptest", proptest(value = "Default::default()"))]
    #[dom(elem = "section")]
    pub content: Vec<Block>,

    /// Whether the island is automatically generated.
    #[serde(alias = "is-automatic", alias = "is_automatic")]
    #[patch(format = "md", format = "smd", format = "myst", format = "ipynb", format = "qmd", format = "latex")]
    #[cfg_attr(feature = "proptest", proptest(value = "None"))]
    pub is_automatic: Option<Boolean>,

    /// Whether the island is a continuation of a previous island.
    #[serde(alias = "is-continuation", alias = "is_continuation")]
    #[patch(format = "latex")]
    #[cfg_attr(feature = "proptest", proptest(value = "None"))]
    pub is_continuation: Option<Boolean>,

    /// The type of the label for the island.
    #[serde(alias = "label-type", alias = "label_type")]
    #[patch(format = "md", format = "smd", format = "myst", format = "ipynb", format = "qmd", format = "latex")]
    #[cfg_attr(feature = "proptest", proptest(value = "None"))]
    pub label_type: Option<LabelType>,

    /// Other IDs for the island, in addition to the primary `id`.
    #[serde(alias = "other-ids", alias = "other_ids", alias = "otherId", alias = "other-id", alias = "other_id")]
    #[serde(default, deserialize_with = "option_one_or_many")]
    #[patch(format = "latex")]
    #[cfg_attr(feature = "proptest", proptest(value = "None"))]
    pub other_ids: Option<Vec<String>>,

    /// The style to apply to the island.
    #[patch(format = "md", format = "smd", format = "myst", format = "ipynb", format = "qmd", format = "latex")]
    #[cfg_attr(feature = "proptest", proptest(value = "None"))]
    pub style: Option<String>,

    /// A unique identifier for a node within a document
    #[serde(skip)]
    #[cfg_attr(feature = "proptest", proptest(value = "Default::default()"))]
    pub uid: NodeUid
}

impl Island {
    const NICK: [u8; 3] = *b"isl";
    
    pub fn node_type(&self) -> NodeType {
        NodeType::Island
    }

    pub fn node_id(&self) -> NodeId {
        NodeId::new(&Self::NICK, &self.uid)
    }
    
    pub fn new(content: Vec<Block>) -> Self {
        Self {
            content,
            ..Default::default()
        }
    }
}
