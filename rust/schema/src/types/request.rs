// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

use super::author::Author;
use super::block::Block;
use super::creative_work_type::CreativeWorkType;
use super::research_object_relation::ResearchObjectRelation;
use super::string::String;

/// A request for research work, evidence, protocol execution, or another contribution.
#[skip_serializing_none]
#[derive(Debug, SmartDefault, Clone, PartialEq, Serialize, InspectNode, ProbeNode, StripNode, WalkNode, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "proptest", derive(Arbitrary))]
#[derive(DeserializeNode)]
#[derive(derive_more::Display)]
#[display("Request")]
#[patch(authors_on = "self")]
pub struct Request {
    /// The type of this item.
    #[cfg_attr(feature = "proptest", proptest(value = "Default::default()"))]
    pub r#type: MustBe!("Request"),

    /// The identifier for this item.
    #[strip(metadata)]
    #[patch(format = "md", format = "smd", format = "myst", format = "qmd", format = "tiptap")]
    #[cfg_attr(feature = "proptest", proptest(value = "None"))]
    #[html(attr = "id")]
    #[jats(attr = "id")]
    pub id: Option<String>,

    /// The type of `CreativeWork` (e.g. article, book, software application).
    #[serde(alias = "work-type", alias = "work_type")]
    #[cfg_attr(feature = "proptest", proptest(value = "None"))]
    pub work_type: Option<CreativeWorkType>,

    /// The work's Digital Object Identifier (https://doi.org/).
    #[cfg_attr(feature = "proptest", proptest(value = "None"))]
    pub doi: Option<String>,

    /// The authors of the `CreativeWork`.
    #[serde(alias = "author")]
    #[serde(default, deserialize_with = "option_one_or_many_string_or_object")]
    #[strip(authors)]
    #[cfg_attr(feature = "proptest", proptest(value = "None"))]
    #[dom(elem = "section")]
    pub authors: Option<Vec<Author>>,

    /// A short label for the research object.
    #[patch(format = "md", format = "smd", format = "myst", format = "ipynb", format = "qmd")]
    #[cfg_attr(feature = "proptest", proptest(value = "None"))]
    #[jats(elem = "label")]
    pub label: Option<String>,

    /// Content of the research object.
    #[serde(deserialize_with = "one_or_many")]
    #[walk]
    #[patch(format = "all")]
    #[cfg_attr(feature = "proptest-min", proptest(strategy = r#"vec_paragraphs(1)"#))]
    #[cfg_attr(feature = "proptest-low", proptest(strategy = r#"vec_blocks_non_recursive(2)"#))]
    #[cfg_attr(feature = "proptest-high", proptest(strategy = r#"vec_blocks_non_recursive(2)"#))]
    #[cfg_attr(feature = "proptest-max", proptest(strategy = r#"vec_blocks_non_recursive(4)"#))]
    #[dom(elem = "aside")]
    pub content: Vec<Block>,

    /// Relations from this research object to other research objects.
    #[serde(alias = "relation")]
    #[serde(default, deserialize_with = "option_one_or_many")]
    #[strip(metadata)]
    #[patch(format = "md", format = "smd", format = "myst", format = "ipynb", format = "qmd", format = "tiptap")]
    #[cfg_attr(feature = "proptest", proptest(value = "None"))]
    pub relations: Option<Vec<ResearchObjectRelation>>,

    /// Non-core optional fields
    #[serde(flatten)]
    #[html(flatten)]
    #[jats(flatten)]
    pub options: Box<RequestOptions>,

    /// A unique identifier for a node within a document
    #[serde(skip)]
    #[cfg_attr(feature = "proptest", proptest(value = "Default::default()"))]
    pub uid: NodeUid
}

/// Shares its fields and implementations with ClaimOptions.
pub type RequestOptions = super::claim::ClaimOptions;

impl Request {
    const NICK: [u8; 3] = *b"rqs";
    
    pub fn node_type(&self) -> NodeType {
        NodeType::Request
    }

    pub fn node_id(&self) -> NodeId {
        NodeId::new(&Self::NICK, &self.uid)
    }
    
    pub fn new(content: Vec<Block>) -> Self {
        Self {
            content,
            ..Default::default()
        }
    }
}
