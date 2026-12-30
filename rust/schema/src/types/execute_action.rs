// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

use super::action_agent::ActionAgent;
use super::action_status_type::ActionStatusType;
use super::date_time::DateTime;
use super::node::Node;
use super::string::String;

/// An action that executes code or another executable node.
#[skip_serializing_none]
#[derive(Debug, SmartDefault, Clone, PartialEq, Serialize, InspectNode, ProbeNode, StripNode, WalkNode, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[serde(rename_all = "camelCase")]
#[derive(DeserializeNode)]
#[derive(derive_more::Display)]
#[display("ExecuteAction")]
pub struct ExecuteAction {
    /// The type of this item.
    pub r#type: MustBe!("ExecuteAction"),

    /// The identifier for this item.
    #[strip(metadata)]
    #[patch(format = "md", format = "smd", format = "myst", format = "qmd", format = "tiptap")]
    #[html(attr = "id")]
    #[jats(attr = "id")]
    pub id: Option<String>,

    /// The current status of the action.
    #[serde(alias = "action-status", alias = "action_status")]
    pub action_status: Option<ActionStatusType>,

    /// The direct performer or driver of the action.
    pub agent: Option<ActionAgent>,

    /// The objects or input values upon which the action is carried out.
    #[serde(alias = "object")]
    #[serde(default)]
    pub objects: Option<Vec<Node>>,

    /// The objects or values produced by the action.
    #[serde(alias = "result")]
    #[serde(default)]
    pub results: Option<Vec<Node>>,

    /// When the action started.
    #[serde(alias = "start-time", alias = "start_time")]
    #[strip(timestamps)]
    pub start_time: Option<DateTime>,

    /// When the action ended.
    #[serde(alias = "end-time", alias = "end_time")]
    #[strip(timestamps)]
    pub end_time: Option<DateTime>,

    /// Non-core optional fields
    #[serde(flatten)]
    #[html(flatten)]
    #[jats(flatten)]
    pub options: Box<ExecuteActionOptions>,

    /// A unique identifier for a node within a document
    #[serde(skip)]
    pub uid: NodeUid
}

/// Shares its fields and implementations with ActionOptions.
pub type ExecuteActionOptions = super::action::ActionOptions;

impl ExecuteAction {
    const NICK: [u8; 3] = *b"exa";
    
    pub fn node_type(&self) -> NodeType {
        NodeType::ExecuteAction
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
