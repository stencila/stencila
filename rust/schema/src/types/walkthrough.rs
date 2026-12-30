// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

use super::boolean::Boolean;
use super::string::String;
use super::walkthrough_step::WalkthroughStep;

/// An interactive walkthrough.
#[skip_serializing_none]
#[derive(Debug, SmartDefault, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[serde(rename_all = "camelCase")]
#[derive(derive_more::Display)]
#[display("Walkthrough")]
#[patch(apply_with = "Walkthrough::apply_with")]
pub struct Walkthrough {
    /// The type of this item.
    pub r#type: MustBe!("Walkthrough"),

    /// The identifier for this item.
    #[strip(metadata)]
    #[patch(format = "md", format = "smd", format = "myst", format = "qmd", format = "tiptap")]
    #[html(attr = "id")]
    #[jats(attr = "id")]
    pub id: Option<String>,

    /// Whether the walkthrough is collapsed
    #[serde(alias = "is-collapsed", alias = "is_collapsed")]
    pub is_collapsed: Option<Boolean>,

    /// The steps making up the walkthrough.
    #[serde(alias = "step")]
    #[serde(deserialize_with = "one_or_many")]
    #[walk]
    #[patch(format = "all")]
    #[dom(elem = "div")]
    pub steps: Vec<WalkthroughStep>,

    /// A unique identifier for a node within a document
    #[serde(skip)]
    pub uid: NodeUid
}

impl Walkthrough {
    const NICK: [u8; 3] = *b"wkt";
    
    pub fn node_type(&self) -> NodeType {
        NodeType::Walkthrough
    }

    pub fn node_id(&self) -> NodeId {
        NodeId::new(&Self::NICK, &self.uid)
    }
    
    pub fn new(steps: Vec<WalkthroughStep>) -> Self {
        Self {
            steps,
            ..Default::default()
        }
    }
}
