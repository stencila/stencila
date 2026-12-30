// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

/// The horizontal alignment of content.
#[derive(Debug, strum::Display, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, SmartDefault, Copy, EnumString, Eq, PartialOrd, Ord, Hash, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[strum(ascii_case_insensitive)]
#[cfg_attr(feature = "proptest", derive(Arbitrary))]
pub enum HorizontalAlignment {
    /// Left align content.
    #[default]
    AlignLeft,

    /// Right align content.
    AlignRight,

    /// Fully justify cell content.
    AlignJustify,

    /// Center align the cell content.
    AlignCenter,

    /// Align the content on a character.
    AlignCharacter,
}
