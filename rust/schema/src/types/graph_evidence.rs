// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

use super::code_location::CodeLocation;
use super::graph_evidence_confidence::GraphEvidenceConfidence;
use super::graph_evidence_kind::GraphEvidenceKind;
use super::graph_gap::GraphGap;
use super::object::Object;
use super::string::String;
use super::thing_variant_or_string::ThingVariantOrString;
use super::timestamp::Timestamp;

/// Evidence from one independent evidentiary basis for a graph edge.
#[skip_serializing_none]
#[derive(Debug, SmartDefault, Clone, PartialEq, Serialize, InspectNode, ProbeNode, StripNode, WalkNode, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[serde(rename_all = "camelCase")]
#[derive(DeserializeNode)]
#[derive(derive_more::Display)]
#[display("GraphEvidence")]
pub struct GraphEvidence {
    /// The type of this item.
    pub r#type: MustBe!("GraphEvidence"),

    /// The identifier for this item.
    #[strip(metadata)]
    #[patch(format = "md", format = "smd", format = "myst", format = "qmd", format = "tiptap")]
    #[html(attr = "id")]
    #[jats(attr = "id")]
    pub id: Option<String>,

    /// The kind of evidence.
    pub kind: GraphEvidenceKind,

    /// The confidence in the evidence.
    pub confidence: Option<GraphEvidenceConfidence>,

    /// The exact location in source text where the evidence was found.
    #[serde(alias = "code-location", alias = "code_location")]
    pub code_location: Option<CodeLocation>,

    /// Non-core optional fields
    #[serde(flatten)]
    #[html(flatten)]
    #[jats(flatten)]
    pub options: Box<GraphEvidenceOptions>,

    /// A unique identifier for a node within a document
    #[serde(skip)]
    pub uid: NodeUid
}

#[skip_serializing_none]
#[derive(Debug, SmartDefault, Clone, PartialEq, Serialize, InspectNode, ProbeNode, StripNode, WalkNode, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[serde(rename_all = "camelCase")]
#[derive(Deserialize, DeserializeOptions)]
pub struct GraphEvidenceOptions {
    /// The evidence carrier or authority, when not sufficiently represented by the code location.
    pub source: Option<ThingVariantOrString>,

    /// When this evidence was recorded.
    #[serde(alias = "recorded-at", alias = "recorded_at")]
    #[strip(timestamps)]
    pub recorded_at: Option<Timestamp>,

    /// Additional machine-readable details about the evidence.
    pub details: Option<Object>,

    /// Optional human-readable explanation of the evidence.
    pub description: Option<String>,

    /// Sourced limitations; absence means no gaps were reported, not complete coverage.
    #[serde(alias = "gap")]
    #[serde(default, deserialize_with = "option_one_or_many")]
    pub gaps: Option<Vec<GraphGap>>,
}

impl GraphEvidence {
    const NICK: [u8; 3] = *b"gev";
    
    pub fn node_type(&self) -> NodeType {
        NodeType::GraphEvidence
    }

    pub fn node_id(&self) -> NodeId {
        NodeId::new(&Self::NICK, &self.uid)
    }
    
    pub fn new(kind: GraphEvidenceKind) -> Self {
        Self {
            kind,
            ..Default::default()
        }
    }
}
