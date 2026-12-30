// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

use super::article::Article;
use super::audio_object::AudioObject;
use super::claim::Claim;
use super::collection::Collection;
use super::comment::Comment;
use super::datatable::Datatable;
use super::evidence::Evidence;
use super::figure::Figure;
use super::file::File;
use super::graph::Graph;
use super::image_object::ImageObject;
use super::media_object::MediaObject;
use super::periodical::Periodical;
use super::protocol::Protocol;
use super::publication_issue::PublicationIssue;
use super::publication_volume::PublicationVolume;
use super::question::Question;
use super::request::Request;
use super::review::Review;
use super::software_application::SoftwareApplication;
use super::software_source_code::SoftwareSourceCode;
use super::table::Table;
use super::video_object::VideoObject;

/// Union type for all types that are descended from `CreativeWork`
#[derive(Debug, strum::Display, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, SmartDefault, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[serde(untagged)]
pub enum CreativeWorkVariant {
    #[default]
    Article(Article),

    AudioObject(AudioObject),

    Claim(Claim),

    Collection(Collection),

    Comment(Comment),

    Datatable(Datatable),

    Evidence(Evidence),

    Figure(Figure),

    File(File),

    Graph(Graph),

    ImageObject(ImageObject),

    MediaObject(MediaObject),

    Periodical(Periodical),

    Protocol(Protocol),

    PublicationIssue(PublicationIssue),

    PublicationVolume(PublicationVolume),

    Question(Question),

    Request(Request),

    Review(Review),

    SoftwareApplication(SoftwareApplication),

    SoftwareSourceCode(SoftwareSourceCode),

    Table(Table),

    VideoObject(VideoObject),
}
