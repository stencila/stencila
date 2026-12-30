// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

use super::block::Block;
use super::call_argument::CallArgument;
use super::execution_mode::ExecutionMode;
use super::string::String;

/// Call another document, optionally with arguments, and include its executed content.
#[skip_serializing_none]
#[derive(Debug, SmartDefault, Clone, PartialEq, Serialize, InspectNode, ProbeNode, StripNode, WalkNode, PatchNode, DomCodec, HtmlCodec, JatsCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "proptest", derive(Arbitrary))]
#[derive(DeserializeNode)]
#[derive(derive_more::Display)]
#[display("CallBlock")]
pub struct CallBlock {
    /// The type of this item.
    #[cfg_attr(feature = "proptest", proptest(value = "Default::default()"))]
    pub r#type: MustBe!("CallBlock"),

    /// The identifier for this item.
    #[strip(metadata)]
    #[patch(format = "md", format = "smd", format = "myst", format = "qmd", format = "tiptap")]
    #[cfg_attr(feature = "proptest", proptest(value = "None"))]
    #[html(attr = "id")]
    #[jats(attr = "id")]
    pub id: Option<String>,

    /// Under which circumstances the node should be executed.
    #[serde(alias = "execution-mode", alias = "execution_mode")]
    #[strip(code)]
    #[patch(format = "md", format = "smd", format = "myst", format = "ipynb", format = "qmd", format = "latex")]
    #[cfg_attr(feature = "proptest", proptest(value = "None"))]
    pub execution_mode: Option<ExecutionMode>,

    /// The external source of the content, a file path or URL.
    #[strip(code)]
    #[patch(format = "md", format = "smd", format = "myst", format = "ipynb", format = "qmd", format = "latex")]
    #[cfg_attr(feature = "proptest-min", proptest(value = r#"String::from("path/to/source.file")"#))]
    #[cfg_attr(feature = "proptest-low", proptest(regex = r#"[a-zA-Z0-9/\-.]{1,30}"#))]
    #[cfg_attr(feature = "proptest-high", proptest(regex = r#"[^\p{C}]{1,100}"#))]
    #[cfg_attr(feature = "proptest-max", proptest(strategy = r#"String::arbitrary()"#))]
    pub source: String,

    /// Media type of the source content.
    #[serde(alias = "encodingFormat", alias = "media-type", alias = "media_type")]
    #[strip(code)]
    #[patch(format = "md", format = "smd", format = "myst", format = "ipynb", format = "qmd")]
    #[cfg_attr(feature = "proptest", proptest(value = "None"))]
    pub media_type: Option<String>,

    /// A query to select a subset of content from the source
    #[strip(code)]
    #[patch(format = "md", format = "smd", format = "myst", format = "ipynb", format = "qmd")]
    #[cfg_attr(feature = "proptest", proptest(value = "None"))]
    pub select: Option<String>,

    /// The structured content decoded from the source.
    #[serde(default, deserialize_with = "option_one_or_many")]
    #[strip(output)]
    #[walk]
    #[patch()]
    #[cfg_attr(feature = "proptest", proptest(value = "None"))]
    #[dom(elem = "div")]
    pub content: Option<Vec<Block>>,

    /// The value of the source document's parameters to call it with
    #[serde(alias = "argument")]
    #[serde(deserialize_with = "one_or_many")]
    #[strip(code)]
    #[patch(format = "md", format = "smd", format = "myst", format = "ipynb", format = "qmd")]
    #[cfg_attr(feature = "proptest-min", proptest(value = r#"Vec::new()"#))]
    #[cfg_attr(feature = "proptest-low", proptest(strategy = r#"vec(CallArgument::arbitrary(), size_range(0..=3))"#))]
    #[cfg_attr(feature = "proptest-high", proptest(strategy = r#"vec(CallArgument::arbitrary(), size_range(0..=10))"#))]
    #[cfg_attr(feature = "proptest-max", proptest(strategy = r#"vec(CallArgument::arbitrary(), size_range(0..=10))"#))]
    #[dom(elem = "div")]
    pub arguments: Vec<CallArgument>,

    /// Non-core optional fields
    #[serde(flatten)]
    #[html(flatten)]
    #[jats(flatten)]
    pub options: Box<CallBlockOptions>,

    /// A unique identifier for a node within a document
    #[serde(skip)]
    #[cfg_attr(feature = "proptest", proptest(value = "Default::default()"))]
    pub uid: NodeUid
}

/// Shares its fields and implementations with IfBlockOptions.
pub type CallBlockOptions = super::if_block::IfBlockOptions;

impl CallBlock {
    const NICK: [u8; 3] = *b"clb";
    
    pub fn node_type(&self) -> NodeType {
        NodeType::CallBlock
    }

    pub fn node_id(&self) -> NodeId {
        NodeId::new(&Self::NICK, &self.uid)
    }
    
    pub fn new(source: String, arguments: Vec<CallArgument>) -> Self {
        Self {
            source,
            arguments,
            ..Default::default()
        }
    }
}
