// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

/// The confidence level for graph evidence.
#[derive(Debug, strum::Display, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, SmartDefault, Copy, EnumString, Eq, PartialOrd, Ord, Hash, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[strum(ascii_case_insensitive)]
pub enum GraphEvidenceConfidence {
    /// Plausible but weakly supported or not independently verified.
    #[default]
    Low,

    /// Supported by one reliable signal, but not enough to treat as definitive.
    Medium,

    /// Supported by multiple corroborating signals or a deterministic local check.
    High,

    /// Directly observed, deterministically proven, or cryptographically attested with no known contrary evidence.
    Certain,
}
