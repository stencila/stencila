// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

use super::author_role::AuthorRole;
use super::organization::Organization;
use super::person::Person;
use super::software_application::SoftwareApplication;

/// A union type for authors of a `CreativeWork` or other type.
#[derive(Debug, strum::Display, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, SmartDefault, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[serde(untagged)]
pub enum Author {
    #[default]
    Person(Person),

    Organization(Organization),

    SoftwareApplication(SoftwareApplication),

    AuthorRole(AuthorRole),
}
