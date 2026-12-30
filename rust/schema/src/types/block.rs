// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

use super::admonition::Admonition;
use super::appendix_break::AppendixBreak;
use super::audio_object::AudioObject;
use super::call_block::CallBlock;
use super::claim::Claim;
use super::code_block::CodeBlock;
use super::code_chunk::CodeChunk;
use super::datatable::Datatable;
use super::evidence::Evidence;
use super::excerpt::Excerpt;
use super::figure::Figure;
use super::file::File;
use super::for_block::ForBlock;
use super::form::Form;
use super::heading::Heading;
use super::if_block::IfBlock;
use super::image_object::ImageObject;
use super::include_block::IncludeBlock;
use super::inlines_block::InlinesBlock;
use super::island::Island;
use super::list::List;
use super::math_block::MathBlock;
use super::page::Page;
use super::paragraph::Paragraph;
use super::protocol::Protocol;
use super::question::Question;
use super::quote_block::QuoteBlock;
use super::raw_block::RawBlock;
use super::request::Request;
use super::section::Section;
use super::styled_block::StyledBlock;
use super::suggestion_block::SuggestionBlock;
use super::supplement::Supplement;
use super::table::Table;
use super::thematic_break::ThematicBreak;
use super::video_object::VideoObject;
use super::walkthrough::Walkthrough;

/// A union type for block content.
#[derive(Debug, strum::Display, Clone, PartialEq, Serialize, InspectNode, ProbeNode, StripNode, WalkNode, SmartDefault, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(FromAutomerge, ToAutomerge))]
#[serde(untagged)]
#[cfg_attr(feature = "proptest", derive(Arbitrary))]
pub enum Block {
    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    Admonition(Admonition),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    #[cfg_attr(feature = "proptest-low", proptest(skip))]
    #[cfg_attr(feature = "proptest-high", proptest(skip))]
    #[cfg_attr(feature = "proptest-max", proptest(skip))]
    AppendixBreak(AppendixBreak),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    #[cfg_attr(feature = "proptest-low", proptest(skip))]
    #[cfg_attr(feature = "proptest-high", proptest(skip))]
    #[cfg_attr(feature = "proptest-max", proptest(skip))]
    AudioObject(AudioObject),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    CallBlock(CallBlock),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    Claim(Claim),

    CodeBlock(CodeBlock),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    CodeChunk(CodeChunk),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    #[cfg_attr(feature = "proptest-low", proptest(skip))]
    #[cfg_attr(feature = "proptest-high", proptest(skip))]
    #[cfg_attr(feature = "proptest-max", proptest(skip))]
    Datatable(Datatable),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    #[cfg_attr(feature = "proptest-low", proptest(skip))]
    #[cfg_attr(feature = "proptest-high", proptest(skip))]
    #[cfg_attr(feature = "proptest-max", proptest(skip))]
    Excerpt(Excerpt),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    Evidence(Evidence),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    Figure(Figure),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    #[cfg_attr(feature = "proptest-low", proptest(skip))]
    #[cfg_attr(feature = "proptest-high", proptest(skip))]
    #[cfg_attr(feature = "proptest-max", proptest(skip))]
    File(File),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    ForBlock(ForBlock),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    #[cfg_attr(feature = "proptest-low", proptest(skip))]
    #[cfg_attr(feature = "proptest-high", proptest(skip))]
    #[cfg_attr(feature = "proptest-max", proptest(skip))]
    Form(Form),

    Heading(Heading),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    IfBlock(IfBlock),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    #[cfg_attr(feature = "proptest-low", proptest(skip))]
    #[cfg_attr(feature = "proptest-high", proptest(skip))]
    #[cfg_attr(feature = "proptest-max", proptest(skip))]
    ImageObject(ImageObject),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    IncludeBlock(IncludeBlock),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    #[cfg_attr(feature = "proptest-low", proptest(skip))]
    #[cfg_attr(feature = "proptest-high", proptest(skip))]
    #[cfg_attr(feature = "proptest-max", proptest(skip))]
    InlinesBlock(InlinesBlock),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    #[cfg_attr(feature = "proptest-low", proptest(skip))]
    #[cfg_attr(feature = "proptest-high", proptest(skip))]
    #[cfg_attr(feature = "proptest-max", proptest(skip))]
    Island(Island),

    List(List),

    MathBlock(MathBlock),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    #[cfg_attr(feature = "proptest-low", proptest(skip))]
    #[cfg_attr(feature = "proptest-high", proptest(skip))]
    #[cfg_attr(feature = "proptest-max", proptest(skip))]
    Page(Page),

    #[default]
    Paragraph(Paragraph),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    Protocol(Protocol),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    Question(Question),

    QuoteBlock(QuoteBlock),

    RawBlock(RawBlock),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    Request(Request),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    Section(Section),

    StyledBlock(StyledBlock),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    #[cfg_attr(feature = "proptest-low", proptest(skip))]
    #[cfg_attr(feature = "proptest-high", proptest(skip))]
    #[cfg_attr(feature = "proptest-max", proptest(skip))]
    SuggestionBlock(SuggestionBlock),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    #[cfg_attr(feature = "proptest-low", proptest(skip))]
    #[cfg_attr(feature = "proptest-high", proptest(skip))]
    #[cfg_attr(feature = "proptest-max", proptest(skip))]
    Supplement(Supplement),

    Table(Table),

    ThematicBreak(ThematicBreak),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    #[cfg_attr(feature = "proptest-low", proptest(skip))]
    #[cfg_attr(feature = "proptest-high", proptest(skip))]
    #[cfg_attr(feature = "proptest-max", proptest(skip))]
    VideoObject(VideoObject),

    #[cfg_attr(feature = "proptest-min", proptest(skip))]
    #[cfg_attr(feature = "proptest-low", proptest(skip))]
    #[cfg_attr(feature = "proptest-high", proptest(skip))]
    #[cfg_attr(feature = "proptest-max", proptest(skip))]
    Walkthrough(Walkthrough),
}

impl crate::dispatch::EntityUnion for Block {
    fn deserialize_entity<'de, D: serde::Deserializer<'de>>(tag: &str, input: D) -> Result<Self, D::Error> {
        match tag {
            "Admonition" => crate::dispatch::selected(input).map(Self::Admonition),
            "AppendixBreak" => crate::dispatch::selected(input).map(Self::AppendixBreak),
            "AudioObject" => crate::dispatch::selected(input).map(Self::AudioObject),
            "CallBlock" => crate::dispatch::selected(input).map(Self::CallBlock),
            "Claim" => crate::dispatch::selected(input).map(Self::Claim),
            "CodeBlock" => crate::dispatch::selected(input).map(Self::CodeBlock),
            "CodeChunk" => crate::dispatch::selected(input).map(Self::CodeChunk),
            "Datatable" => crate::dispatch::selected(input).map(Self::Datatable),
            "Excerpt" => crate::dispatch::selected(input).map(Self::Excerpt),
            "Evidence" => crate::dispatch::selected(input).map(Self::Evidence),
            "Figure" => crate::dispatch::selected(input).map(Self::Figure),
            "File" => crate::dispatch::selected(input).map(Self::File),
            "ForBlock" => crate::dispatch::selected(input).map(Self::ForBlock),
            "Form" => crate::dispatch::selected(input).map(Self::Form),
            "Heading" => crate::dispatch::selected(input).map(Self::Heading),
            "IfBlock" => crate::dispatch::selected(input).map(Self::IfBlock),
            "ImageObject" => crate::dispatch::selected(input).map(Self::ImageObject),
            "IncludeBlock" => crate::dispatch::selected(input).map(Self::IncludeBlock),
            "InlinesBlock" => crate::dispatch::selected(input).map(Self::InlinesBlock),
            "Island" => crate::dispatch::selected(input).map(Self::Island),
            "List" => crate::dispatch::selected(input).map(Self::List),
            "MathBlock" => crate::dispatch::selected(input).map(Self::MathBlock),
            "Page" => crate::dispatch::selected(input).map(Self::Page),
            "Paragraph" => crate::dispatch::selected(input).map(Self::Paragraph),
            "Protocol" => crate::dispatch::selected(input).map(Self::Protocol),
            "Question" => crate::dispatch::selected(input).map(Self::Question),
            "QuoteBlock" => crate::dispatch::selected(input).map(Self::QuoteBlock),
            "RawBlock" => crate::dispatch::selected(input).map(Self::RawBlock),
            "Request" => crate::dispatch::selected(input).map(Self::Request),
            "Section" => crate::dispatch::selected(input).map(Self::Section),
            "StyledBlock" => crate::dispatch::selected(input).map(Self::StyledBlock),
            "SuggestionBlock" => crate::dispatch::selected(input).map(Self::SuggestionBlock),
            "Supplement" => crate::dispatch::selected(input).map(Self::Supplement),
            "Table" => crate::dispatch::selected(input).map(Self::Table),
            "ThematicBreak" => crate::dispatch::selected(input).map(Self::ThematicBreak),
            "VideoObject" => crate::dispatch::selected(input).map(Self::VideoObject),
            "Walkthrough" => crate::dispatch::selected(input).map(Self::Walkthrough),
            _ => Err(serde::de::Error::custom(format_args!("unknown Block type {tag}"))),
        }
    }
}
