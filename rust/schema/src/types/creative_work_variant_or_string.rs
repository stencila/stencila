// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

use super::creative_work_variant::CreativeWorkVariant;
use super::string::String;

/// [`CreativeWorkVariant`] or [`String`]
#[derive(Debug, strum::Display, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, SmartDefault, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[serde(untagged)]
pub enum CreativeWorkVariantOrString {
    #[default]
    CreativeWorkVariant(CreativeWorkVariant),

    String(String),
}
