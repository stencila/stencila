// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

use super::code_location::CodeLocation;
use super::message_level::MessageLevel;
use super::string::String;

/// An error, warning or log message generated during execution.
#[skip_serializing_none]
#[derive(Debug, SmartDefault, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[serde(rename_all = "camelCase")]
#[derive(derive_more::Display)]
#[display("ExecutionMessage")]
pub struct ExecutionMessage {
    /// The type of this item.
    pub r#type: MustBe!("ExecutionMessage"),

    /// The identifier for this item.
    #[strip(metadata)]
    #[patch(format = "md", format = "smd", format = "myst", format = "qmd", format = "tiptap")]
    #[html(attr = "id")]
    #[jats(attr = "id")]
    pub id: Option<String>,

    /// The severity level of the message.
    pub level: MessageLevel,

    /// The text of the message.
    pub message: String,

    /// The type of error e.g. "SyntaxError", "ZeroDivisionError".
    #[serde(alias = "error-type", alias = "error_type")]
    pub error_type: Option<String>,

    /// The location that the error occurred or other message emanated from.
    #[serde(alias = "code-location", alias = "code_location")]
    #[dom(with = "CodeLocation::to_dom_attr")]
    pub code_location: Option<CodeLocation>,

    /// Stack trace leading up to the error.
    #[serde(alias = "trace", alias = "stack-trace", alias = "stack_trace")]
    pub stack_trace: Option<String>,

    /// A unique identifier for a node within a document
    #[serde(skip)]
    pub uid: NodeUid
}

impl ExecutionMessage {
    const NICK: [u8; 3] = *b"eme";
    
    pub fn node_type(&self) -> NodeType {
        NodeType::ExecutionMessage
    }

    pub fn node_id(&self) -> NodeId {
        NodeId::new(&Self::NICK, &self.uid)
    }
    
    pub fn new(level: MessageLevel, message: String) -> Self {
        Self {
            level,
            message,
            ..Default::default()
        }
    }
}
