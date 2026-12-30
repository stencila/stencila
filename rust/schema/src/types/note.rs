// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

use super::block::Block;
use super::note_type::NoteType;
use super::string::String;

/// A note associated with document content.
#[skip_serializing_none]
#[derive(Debug, SmartDefault, Clone, PartialEq, Serialize, Deserialize, InspectNode, ProbeNode, StripNode, WalkNode, PatchNode, DomCodec, HtmlCodec, JatsCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "proptest", derive(Arbitrary))]
#[derive(derive_more::Display)]
#[display("Note")]
#[jats(elem = "fn", attribs(fn__type = "custom"))]
pub struct Note {
    /// The type of this item.
    #[cfg_attr(feature = "proptest", proptest(value = "Default::default()"))]
    pub r#type: MustBe!("Note"),

    /// The identifier for this item.
    #[strip(metadata)]
    #[patch(format = "md", format = "smd", format = "myst", format = "qmd", format = "tiptap")]
    #[cfg_attr(feature = "proptest", proptest(value = "None"))]
    #[html(attr = "id")]
    #[jats(attr = "id")]
    pub id: Option<String>,

    /// Determines where the note content is displayed within the document.
    #[serde(alias = "note-type", alias = "note_type")]
    #[patch(format = "md", format = "smd", format = "myst", format = "ipynb", format = "qmd")]
    #[cfg_attr(feature = "proptest-min", proptest(value = r#"NoteType::Footnote"#))]
    #[cfg_attr(feature = "proptest-low", proptest(value = r#"NoteType::Footnote"#))]
    #[cfg_attr(feature = "proptest-high", proptest(strategy = r#"NoteType::arbitrary()"#))]
    #[cfg_attr(feature = "proptest-max", proptest(strategy = r#"NoteType::arbitrary()"#))]
    #[jats(attr = "custom-type")]
    pub note_type: NoteType,

    /// Content of the note, usually a paragraph.
    #[serde(deserialize_with = "one_or_many")]
    #[walk]
    #[patch(format = "all")]
    #[cfg_attr(feature = "proptest-min", proptest(value = r#"vec![p([t("Note paragraph")])]"#))]
    #[cfg_attr(feature = "proptest-low", proptest(value = r#"vec![p([t("Note paragraph")])]"#))]
    #[cfg_attr(feature = "proptest-high", proptest(value = r#"vec![p([t("Note paragraph")])]"#))]
    #[cfg_attr(feature = "proptest-max", proptest(value = r#"vec![p([t("Note paragraph")])]"#))]
    #[dom(elem = "aside")]
    pub content: Vec<Block>,

    /// A unique identifier for a node within a document
    #[serde(skip)]
    #[cfg_attr(feature = "proptest", proptest(value = "Default::default()"))]
    pub uid: NodeUid
}

impl Note {
    const NICK: [u8; 3] = *b"not";
    
    pub fn node_type(&self) -> NodeType {
        NodeType::Note
    }

    pub fn node_id(&self) -> NodeId {
        NodeId::new(&Self::NICK, &self.uid)
    }
    
    pub fn new(note_type: NoteType, content: Vec<Block>) -> Self {
        Self {
            note_type,
            content,
            ..Default::default()
        }
    }
}
