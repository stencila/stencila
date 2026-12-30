// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

/// The status of an action.
#[derive(Debug, strum::Display, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, SmartDefault, Copy, EnumString, Eq, PartialOrd, Ord, Hash, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[strum(ascii_case_insensitive)]
pub enum ActionStatusType {
    /// The action is proposed or possible but has not started.
    #[default]
    PotentialActionStatus,

    /// The action is currently in progress.
    ActiveActionStatus,

    /// The action has completed successfully.
    CompletedActionStatus,

    /// The action failed.
    FailedActionStatus,
}
