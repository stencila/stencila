// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

use super::citation::Citation;
use super::text::Text;

/// [`Citation`] or [`Text`]
#[derive(Debug, strum::Display, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, SmartDefault, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[serde(untagged)]
pub enum CitationOrText {
    #[default]
    Citation(Citation),

    Text(Text),
}
