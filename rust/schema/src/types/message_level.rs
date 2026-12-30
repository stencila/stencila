// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

/// A severity level for a message.
#[derive(Debug, strum::Display, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, SmartDefault, Copy, EnumString, Eq, PartialOrd, Ord, Hash, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[strum(ascii_case_insensitive)]
pub enum MessageLevel {
    /// A tracing message
    #[default]
    Trace,

    /// A debug message
    Debug,

    /// An information message
    Info,

    /// A warning message
    Warning,

    /// An error message
    Error,

    /// An exception message
    Exception,
}
