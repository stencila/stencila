// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

use super::organization::Organization;
use super::person::Person;
use super::software_application::SoftwareApplication;

/// A human, organization, or software application that performs, provides, or participates in an action.
#[derive(Debug, strum::Display, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, SmartDefault, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[serde(untagged)]
pub enum ActionAgent {
    /// A human actor.
    #[default]
    Person(Person),

    /// An organization responsible for the action.
    Organization(Organization),

    /// A software tool or application that performed or assisted the action.
    SoftwareApplication(SoftwareApplication),
}
