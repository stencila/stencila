// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

/// A category of suggested edit.
#[derive(Debug, strum::Display, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, SmartDefault, Copy, EnumString, Eq, PartialOrd, Ord, Hash, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[strum(ascii_case_insensitive)]
pub enum SuggestionType {
    /// The suggestion is an insertion of new content.
    #[default]
    Insert,

    /// The suggestion is a deletion of existing content.
    Delete,

    /// The suggestion is a replacement of existing content with new content.
    Replace,
}
