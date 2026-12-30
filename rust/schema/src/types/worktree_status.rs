// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

/// The status of a source worktree relative to a commit.
#[derive(Debug, strum::Display, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, SmartDefault, Copy, EnumString, Eq, PartialOrd, Ord, Hash, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[strum(ascii_case_insensitive)]
pub enum WorktreeStatus {
    /// The source worktree matched the recorded commit with no known uncommitted or untracked changes.
    #[default]
    Clean,

    /// The source worktree had tracked changes that were not represented by the recorded commit.
    Dirty,

    /// The source file or relevant worktree content was not tracked by version control.
    Untracked,
}
