// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

use super::string::String;
use super::thing_variant::ThingVariant;

/// [`ThingVariant`] or [`String`]
#[derive(Debug, strum::Display, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, SmartDefault, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(ToAutomerge))]
#[serde(untagged)]
pub enum ThingVariantOrString {
    #[default]
    ThingVariant(ThingVariant),

    String(String),
}
