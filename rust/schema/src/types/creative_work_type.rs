// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

/// A category of creative work.
#[derive(Debug, strum::Display, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, SmartDefault, Copy, EnumString, Eq, PartialOrd, Ord, Hash, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[strum(ascii_case_insensitive)]
pub enum CreativeWorkType {
    #[default]
    Article,

    AudioObject,

    Blog,

    Book,

    Chapter,

    Claim,

    Collection,

    Comment,

    Dataset,

    Datatable,

    Drawing,

    Evidence,

    Figure,

    File,

    Graph,

    ImageObject,

    Legislation,

    Manuscript,

    Map,

    MediaObject,

    Periodical,

    Photograph,

    Poster,

    Presentation,

    Protocol,

    PublicationIssue,

    PublicationVolume,

    Question,

    Report,

    Request,

    Review,

    SoftwareApplication,

    SoftwareRepository,

    SoftwareSourceCode,

    Table,

    Thesis,

    VideoObject,

    WebPage,
}
