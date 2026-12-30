// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

/// A boundary for node execution.
#[derive(Debug, strum::Display, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, SmartDefault, Copy, EnumString, Eq, PartialOrd, Ord, Hash, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[strum(ascii_case_insensitive)]
pub enum ExecutionBounds {
    /// Execute within the main set of kernels with full capabilities.
    #[default]
    Main,

    /// Execute within a forked set of kernels with full capabilities.
    Fork,

    /// Execute within a forked set of kernels with restricted capabilities.
    Box,
}
