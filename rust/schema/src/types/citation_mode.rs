// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

/// The presentation mode of a citation.
#[derive(Debug, strum::Display, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, SmartDefault, Copy, EnumString, Eq, PartialOrd, Ord, Hash, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[strum(ascii_case_insensitive)]
pub enum CitationMode {
    #[default]
    Parenthetical,

    Narrative,

    NarrativeAuthor,

    NarrativeYear,
}
