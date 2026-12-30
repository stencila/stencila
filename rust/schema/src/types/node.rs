// Generated file; do not edit. See `schema-gen` crate.

use crate::prelude::*;

use super::action::Action;
use super::admonition::Admonition;
use super::annotation::Annotation;
use super::appendix_break::AppendixBreak;
use super::array::Array;
use super::array_hint::ArrayHint;
use super::array_validator::ArrayValidator;
use super::article::Article;
use super::audio_object::AudioObject;
use super::author_role::AuthorRole;
use super::bibliography::Bibliography;
use super::boolean::Boolean;
use super::boolean_validator::BooleanValidator;
use super::boundary::Boundary;
use super::brand::Brand;
use super::button::Button;
use super::call_argument::CallArgument;
use super::call_block::CallBlock;
use super::citation::Citation;
use super::citation_group::CitationGroup;
use super::claim::Claim;
use super::code_block::CodeBlock;
use super::code_chunk::CodeChunk;
use super::code_expression::CodeExpression;
use super::code_inline::CodeInline;
use super::code_location::CodeLocation;
use super::collection::Collection;
use super::comment::Comment;
use super::compilation_digest::CompilationDigest;
use super::compilation_message::CompilationMessage;
use super::constant_validator::ConstantValidator;
use super::contact_point::ContactPoint;
use super::container_image::ContainerImage;
use super::convert_action::ConvertAction;
use super::create_action::CreateAction;
use super::creative_work::CreativeWork;
use super::datatable::Datatable;
use super::datatable_column::DatatableColumn;
use super::datatable_column_hint::DatatableColumnHint;
use super::datatable_hint::DatatableHint;
use super::date::Date;
use super::date_time::DateTime;
use super::date_time_validator::DateTimeValidator;
use super::date_validator::DateValidator;
use super::defined_term::DefinedTerm;
use super::directory::Directory;
use super::duration::Duration;
use super::duration_validator::DurationValidator;
use super::emphasis::Emphasis;
use super::enum_validator::EnumValidator;
use super::enumeration::Enumeration;
use super::evidence::Evidence;
use super::excerpt::Excerpt;
use super::execute_action::ExecuteAction;
use super::execution_message::ExecutionMessage;
use super::execution_tag::ExecutionTag;
use super::figure::Figure;
use super::file::File;
use super::for_block::ForBlock;
use super::form::Form;
use super::function::Function;
use super::grant::Grant;
use super::graph::Graph;
use super::graph_edge::GraphEdge;
use super::graph_evidence::GraphEvidence;
use super::graph_gap::GraphGap;
use super::graph_gap_target::GraphGapTarget;
use super::graph_node::GraphNode;
use super::heading::Heading;
use super::icon::Icon;
use super::if_block::IfBlock;
use super::if_block_clause::IfBlockClause;
use super::image_object::ImageObject;
use super::include_block::IncludeBlock;
use super::inlines_block::InlinesBlock;
use super::integer::Integer;
use super::integer_validator::IntegerValidator;
use super::island::Island;
use super::link::Link;
use super::list::List;
use super::list_item::ListItem;
use super::math_block::MathBlock;
use super::math_inline::MathInline;
use super::media_object::MediaObject;
use super::monetary_grant::MonetaryGrant;
use super::note::Note;
use super::null::Null;
use super::number::Number;
use super::number_validator::NumberValidator;
use super::object::Object;
use super::object_hint::ObjectHint;
use super::organization::Organization;
use super::page::Page;
use super::paragraph::Paragraph;
use super::parameter::Parameter;
use super::periodical::Periodical;
use super::person::Person;
use super::postal_address::PostalAddress;
use super::product::Product;
use super::property_value::PropertyValue;
use super::protocol::Protocol;
use super::publication_issue::PublicationIssue;
use super::publication_volume::PublicationVolume;
use super::question::Question;
use super::quote_block::QuoteBlock;
use super::quote_inline::QuoteInline;
use super::raw_block::RawBlock;
use super::reference::Reference;
use super::request::Request;
use super::research_object_relation::ResearchObjectRelation;
use super::review::Review;
use super::section::Section;
use super::sentence::Sentence;
use super::software_application::SoftwareApplication;
use super::software_source_code::SoftwareSourceCode;
use super::strikeout::Strikeout;
use super::string::String;
use super::string_hint::StringHint;
use super::string_validator::StringValidator;
use super::strong::Strong;
use super::styled_block::StyledBlock;
use super::styled_inline::StyledInline;
use super::subscript::Subscript;
use super::suggestion_block::SuggestionBlock;
use super::suggestion_inline::SuggestionInline;
use super::superscript::Superscript;
use super::supplement::Supplement;
use super::symbolic_link::SymbolicLink;
use super::table::Table;
use super::table_cell::TableCell;
use super::table_row::TableRow;
use super::text::Text;
use super::thematic_break::ThematicBreak;
use super::thing::Thing;
use super::time::Time;
use super::time_validator::TimeValidator;
use super::timestamp::Timestamp;
use super::timestamp_validator::TimestampValidator;
use super::tuple_validator::TupleValidator;
use super::underline::Underline;
use super::unknown::Unknown;
use super::unsigned_integer::UnsignedInteger;
use super::variable::Variable;
use super::video_object::VideoObject;
use super::walkthrough::Walkthrough;
use super::walkthrough_step::WalkthroughStep;

/// Union type for all types in this schema, including primitives and entities
#[derive(Debug, strum::Display, Clone, PartialEq, Serialize, InspectNode, ProbeNode, StripNode, WalkNode, SmartDefault, PatchNode, DomCodec, HtmlCodec, JatsCodec, LatexCodec, MarkdownCodec, TextCodec)]
#[cfg_attr(feature = "automerge", derive(ToAutomerge))]
#[serde(untagged)]
pub enum Node {
    #[default]
    Null(Null),

    Boolean(Boolean),

    Integer(Integer),

    UnsignedInteger(UnsignedInteger),

    Number(Number),

    String(String),

    Array(Array),

    Action(Action),

    Admonition(Admonition),

    Annotation(Annotation),

    AppendixBreak(AppendixBreak),

    ArrayHint(ArrayHint),

    ArrayValidator(ArrayValidator),

    Article(Article),

    AudioObject(AudioObject),

    AuthorRole(AuthorRole),

    Bibliography(Bibliography),

    BooleanValidator(BooleanValidator),

    Boundary(Boundary),

    Brand(Brand),

    Button(Button),

    CallArgument(CallArgument),

    CallBlock(CallBlock),

    Citation(Citation),

    CitationGroup(CitationGroup),

    Claim(Claim),

    CodeBlock(CodeBlock),

    CodeChunk(CodeChunk),

    CodeExpression(CodeExpression),

    CodeInline(CodeInline),

    CodeLocation(CodeLocation),

    Collection(Collection),

    Comment(Comment),

    CompilationDigest(CompilationDigest),

    CompilationMessage(CompilationMessage),

    ConstantValidator(ConstantValidator),

    ContactPoint(ContactPoint),

    ContainerImage(ContainerImage),

    ConvertAction(ConvertAction),

    CreateAction(CreateAction),

    CreativeWork(CreativeWork),

    Datatable(Datatable),

    DatatableColumn(DatatableColumn),

    DatatableColumnHint(DatatableColumnHint),

    DatatableHint(DatatableHint),

    Date(Date),

    DateTime(DateTime),

    DateTimeValidator(DateTimeValidator),

    DateValidator(DateValidator),

    DefinedTerm(DefinedTerm),

    Directory(Directory),

    Duration(Duration),

    DurationValidator(DurationValidator),

    Emphasis(Emphasis),

    EnumValidator(EnumValidator),

    Enumeration(Enumeration),

    Evidence(Evidence),

    Excerpt(Excerpt),

    ExecuteAction(ExecuteAction),

    ExecutionMessage(ExecutionMessage),

    ExecutionTag(ExecutionTag),

    Figure(Figure),

    File(File),

    ForBlock(ForBlock),

    Form(Form),

    Function(Function),

    Grant(Grant),

    Graph(Graph),

    GraphEdge(GraphEdge),

    GraphEvidence(GraphEvidence),

    GraphGap(GraphGap),

    GraphGapTarget(GraphGapTarget),

    GraphNode(GraphNode),

    Heading(Heading),

    Icon(Icon),

    IfBlock(IfBlock),

    IfBlockClause(IfBlockClause),

    ImageObject(ImageObject),

    IncludeBlock(IncludeBlock),

    InlinesBlock(InlinesBlock),

    IntegerValidator(IntegerValidator),

    Island(Island),

    Link(Link),

    List(List),

    ListItem(ListItem),

    MathBlock(MathBlock),

    MathInline(MathInline),

    MediaObject(MediaObject),

    MonetaryGrant(MonetaryGrant),

    Note(Note),

    NumberValidator(NumberValidator),

    ObjectHint(ObjectHint),

    Organization(Organization),

    Page(Page),

    Paragraph(Paragraph),

    Parameter(Parameter),

    Periodical(Periodical),

    Person(Person),

    PostalAddress(PostalAddress),

    Product(Product),

    PropertyValue(PropertyValue),

    Protocol(Protocol),

    PublicationIssue(PublicationIssue),

    PublicationVolume(PublicationVolume),

    Question(Question),

    QuoteBlock(QuoteBlock),

    QuoteInline(QuoteInline),

    RawBlock(RawBlock),

    Reference(Reference),

    Request(Request),

    ResearchObjectRelation(ResearchObjectRelation),

    Review(Review),

    Section(Section),

    Sentence(Sentence),

    SoftwareApplication(SoftwareApplication),

    SoftwareSourceCode(SoftwareSourceCode),

    Strikeout(Strikeout),

    StringHint(StringHint),

    StringValidator(StringValidator),

    Strong(Strong),

    StyledBlock(StyledBlock),

    StyledInline(StyledInline),

    Subscript(Subscript),

    SuggestionBlock(SuggestionBlock),

    SuggestionInline(SuggestionInline),

    Superscript(Superscript),

    Supplement(Supplement),

    SymbolicLink(SymbolicLink),

    Table(Table),

    TableCell(TableCell),

    TableRow(TableRow),

    Text(Text),

    ThematicBreak(ThematicBreak),

    Thing(Thing),

    Time(Time),

    TimeValidator(TimeValidator),

    Timestamp(Timestamp),

    TimestampValidator(TimestampValidator),

    TupleValidator(TupleValidator),

    Underline(Underline),

    Unknown(Unknown),

    Variable(Variable),

    VideoObject(VideoObject),

    Walkthrough(Walkthrough),

    WalkthroughStep(WalkthroughStep),

    Object(Object),
}

impl crate::dispatch::EntityUnion for Node {
    fn deserialize_entity<'de, D: serde::Deserializer<'de>>(tag: &str, input: D) -> Result<Self, D::Error> {
        match tag {
            "Action" => crate::dispatch::selected(input).map(Self::Action),
            "Admonition" => crate::dispatch::selected(input).map(Self::Admonition),
            "Annotation" => crate::dispatch::selected(input).map(Self::Annotation),
            "AppendixBreak" => crate::dispatch::selected(input).map(Self::AppendixBreak),
            "ArrayHint" => crate::dispatch::selected(input).map(Self::ArrayHint),
            "ArrayValidator" => crate::dispatch::selected(input).map(Self::ArrayValidator),
            "Article" => crate::dispatch::selected(input).map(Self::Article),
            "AudioObject" => crate::dispatch::selected(input).map(Self::AudioObject),
            "AuthorRole" => crate::dispatch::selected(input).map(Self::AuthorRole),
            "Bibliography" => crate::dispatch::selected(input).map(Self::Bibliography),
            "BooleanValidator" => crate::dispatch::selected(input).map(Self::BooleanValidator),
            "Boundary" => crate::dispatch::selected(input).map(Self::Boundary),
            "Brand" => crate::dispatch::selected(input).map(Self::Brand),
            "Button" => crate::dispatch::selected(input).map(Self::Button),
            "CallArgument" => crate::dispatch::selected(input).map(Self::CallArgument),
            "CallBlock" => crate::dispatch::selected(input).map(Self::CallBlock),
            "Citation" => crate::dispatch::selected(input).map(Self::Citation),
            "CitationGroup" => crate::dispatch::selected(input).map(Self::CitationGroup),
            "Claim" => crate::dispatch::selected(input).map(Self::Claim),
            "CodeBlock" => crate::dispatch::selected(input).map(Self::CodeBlock),
            "CodeChunk" => crate::dispatch::selected(input).map(Self::CodeChunk),
            "CodeExpression" => crate::dispatch::selected(input).map(Self::CodeExpression),
            "CodeInline" => crate::dispatch::selected(input).map(Self::CodeInline),
            "CodeLocation" => crate::dispatch::selected(input).map(Self::CodeLocation),
            "Collection" => crate::dispatch::selected(input).map(Self::Collection),
            "Comment" => crate::dispatch::selected(input).map(Self::Comment),
            "CompilationDigest" => crate::dispatch::selected(input).map(Self::CompilationDigest),
            "CompilationMessage" => crate::dispatch::selected(input).map(Self::CompilationMessage),
            "ConstantValidator" => crate::dispatch::selected(input).map(Self::ConstantValidator),
            "ContactPoint" => crate::dispatch::selected(input).map(Self::ContactPoint),
            "ContainerImage" => crate::dispatch::selected(input).map(Self::ContainerImage),
            "ConvertAction" => crate::dispatch::selected(input).map(Self::ConvertAction),
            "CreateAction" => crate::dispatch::selected(input).map(Self::CreateAction),
            "CreativeWork" => crate::dispatch::selected(input).map(Self::CreativeWork),
            "Datatable" => crate::dispatch::selected(input).map(Self::Datatable),
            "DatatableColumn" => crate::dispatch::selected(input).map(Self::DatatableColumn),
            "DatatableColumnHint" => crate::dispatch::selected(input).map(Self::DatatableColumnHint),
            "DatatableHint" => crate::dispatch::selected(input).map(Self::DatatableHint),
            "Date" => crate::dispatch::selected(input).map(Self::Date),
            "DateTime" => crate::dispatch::selected(input).map(Self::DateTime),
            "DateTimeValidator" => crate::dispatch::selected(input).map(Self::DateTimeValidator),
            "DateValidator" => crate::dispatch::selected(input).map(Self::DateValidator),
            "DefinedTerm" => crate::dispatch::selected(input).map(Self::DefinedTerm),
            "Directory" => crate::dispatch::selected(input).map(Self::Directory),
            "Duration" => crate::dispatch::selected(input).map(Self::Duration),
            "DurationValidator" => crate::dispatch::selected(input).map(Self::DurationValidator),
            "Emphasis" => crate::dispatch::selected(input).map(Self::Emphasis),
            "EnumValidator" => crate::dispatch::selected(input).map(Self::EnumValidator),
            "Enumeration" => crate::dispatch::selected(input).map(Self::Enumeration),
            "Evidence" => crate::dispatch::selected(input).map(Self::Evidence),
            "Excerpt" => crate::dispatch::selected(input).map(Self::Excerpt),
            "ExecuteAction" => crate::dispatch::selected(input).map(Self::ExecuteAction),
            "ExecutionMessage" => crate::dispatch::selected(input).map(Self::ExecutionMessage),
            "ExecutionTag" => crate::dispatch::selected(input).map(Self::ExecutionTag),
            "Figure" => crate::dispatch::selected(input).map(Self::Figure),
            "File" => crate::dispatch::selected(input).map(Self::File),
            "ForBlock" => crate::dispatch::selected(input).map(Self::ForBlock),
            "Form" => crate::dispatch::selected(input).map(Self::Form),
            "Function" => crate::dispatch::selected(input).map(Self::Function),
            "Grant" => crate::dispatch::selected(input).map(Self::Grant),
            "Graph" => crate::dispatch::selected(input).map(Self::Graph),
            "GraphEdge" => crate::dispatch::selected(input).map(Self::GraphEdge),
            "GraphEvidence" => crate::dispatch::selected(input).map(Self::GraphEvidence),
            "GraphGap" => crate::dispatch::selected(input).map(Self::GraphGap),
            "GraphGapTarget" => crate::dispatch::selected(input).map(Self::GraphGapTarget),
            "GraphNode" => crate::dispatch::selected(input).map(Self::GraphNode),
            "Heading" => crate::dispatch::selected(input).map(Self::Heading),
            "Icon" => crate::dispatch::selected(input).map(Self::Icon),
            "IfBlock" => crate::dispatch::selected(input).map(Self::IfBlock),
            "IfBlockClause" => crate::dispatch::selected(input).map(Self::IfBlockClause),
            "ImageObject" => crate::dispatch::selected(input).map(Self::ImageObject),
            "IncludeBlock" => crate::dispatch::selected(input).map(Self::IncludeBlock),
            "InlinesBlock" => crate::dispatch::selected(input).map(Self::InlinesBlock),
            "IntegerValidator" => crate::dispatch::selected(input).map(Self::IntegerValidator),
            "Island" => crate::dispatch::selected(input).map(Self::Island),
            "Link" => crate::dispatch::selected(input).map(Self::Link),
            "List" => crate::dispatch::selected(input).map(Self::List),
            "ListItem" => crate::dispatch::selected(input).map(Self::ListItem),
            "MathBlock" => crate::dispatch::selected(input).map(Self::MathBlock),
            "MathInline" => crate::dispatch::selected(input).map(Self::MathInline),
            "MediaObject" => crate::dispatch::selected(input).map(Self::MediaObject),
            "MonetaryGrant" => crate::dispatch::selected(input).map(Self::MonetaryGrant),
            "Note" => crate::dispatch::selected(input).map(Self::Note),
            "NumberValidator" => crate::dispatch::selected(input).map(Self::NumberValidator),
            "ObjectHint" => crate::dispatch::selected(input).map(Self::ObjectHint),
            "Organization" => crate::dispatch::selected(input).map(Self::Organization),
            "Page" => crate::dispatch::selected(input).map(Self::Page),
            "Paragraph" => crate::dispatch::selected(input).map(Self::Paragraph),
            "Parameter" => crate::dispatch::selected(input).map(Self::Parameter),
            "Periodical" => crate::dispatch::selected(input).map(Self::Periodical),
            "Person" => crate::dispatch::selected(input).map(Self::Person),
            "PostalAddress" => crate::dispatch::selected(input).map(Self::PostalAddress),
            "Product" => crate::dispatch::selected(input).map(Self::Product),
            "PropertyValue" => crate::dispatch::selected(input).map(Self::PropertyValue),
            "Protocol" => crate::dispatch::selected(input).map(Self::Protocol),
            "PublicationIssue" => crate::dispatch::selected(input).map(Self::PublicationIssue),
            "PublicationVolume" => crate::dispatch::selected(input).map(Self::PublicationVolume),
            "Question" => crate::dispatch::selected(input).map(Self::Question),
            "QuoteBlock" => crate::dispatch::selected(input).map(Self::QuoteBlock),
            "QuoteInline" => crate::dispatch::selected(input).map(Self::QuoteInline),
            "RawBlock" => crate::dispatch::selected(input).map(Self::RawBlock),
            "Reference" => crate::dispatch::selected(input).map(Self::Reference),
            "Request" => crate::dispatch::selected(input).map(Self::Request),
            "ResearchObjectRelation" => crate::dispatch::selected(input).map(Self::ResearchObjectRelation),
            "Review" => crate::dispatch::selected(input).map(Self::Review),
            "Section" => crate::dispatch::selected(input).map(Self::Section),
            "Sentence" => crate::dispatch::selected(input).map(Self::Sentence),
            "SoftwareApplication" => crate::dispatch::selected(input).map(Self::SoftwareApplication),
            "SoftwareSourceCode" => crate::dispatch::selected(input).map(Self::SoftwareSourceCode),
            "Strikeout" => crate::dispatch::selected(input).map(Self::Strikeout),
            "StringHint" => crate::dispatch::selected(input).map(Self::StringHint),
            "StringValidator" => crate::dispatch::selected(input).map(Self::StringValidator),
            "Strong" => crate::dispatch::selected(input).map(Self::Strong),
            "StyledBlock" => crate::dispatch::selected(input).map(Self::StyledBlock),
            "StyledInline" => crate::dispatch::selected(input).map(Self::StyledInline),
            "Subscript" => crate::dispatch::selected(input).map(Self::Subscript),
            "SuggestionBlock" => crate::dispatch::selected(input).map(Self::SuggestionBlock),
            "SuggestionInline" => crate::dispatch::selected(input).map(Self::SuggestionInline),
            "Superscript" => crate::dispatch::selected(input).map(Self::Superscript),
            "Supplement" => crate::dispatch::selected(input).map(Self::Supplement),
            "SymbolicLink" => crate::dispatch::selected(input).map(Self::SymbolicLink),
            "Table" => crate::dispatch::selected(input).map(Self::Table),
            "TableCell" => crate::dispatch::selected(input).map(Self::TableCell),
            "TableRow" => crate::dispatch::selected(input).map(Self::TableRow),
            "Text" => crate::dispatch::selected(input).map(Self::Text),
            "ThematicBreak" => crate::dispatch::selected(input).map(Self::ThematicBreak),
            "Thing" => crate::dispatch::selected(input).map(Self::Thing),
            "Time" => crate::dispatch::selected(input).map(Self::Time),
            "TimeValidator" => crate::dispatch::selected(input).map(Self::TimeValidator),
            "Timestamp" => crate::dispatch::selected(input).map(Self::Timestamp),
            "TimestampValidator" => crate::dispatch::selected(input).map(Self::TimestampValidator),
            "TupleValidator" => crate::dispatch::selected(input).map(Self::TupleValidator),
            "Underline" => crate::dispatch::selected(input).map(Self::Underline),
            "Unknown" => crate::dispatch::selected(input).map(Self::Unknown),
            "Variable" => crate::dispatch::selected(input).map(Self::Variable),
            "VideoObject" => crate::dispatch::selected(input).map(Self::VideoObject),
            "Walkthrough" => crate::dispatch::selected(input).map(Self::Walkthrough),
            "WalkthroughStep" => crate::dispatch::selected(input).map(Self::WalkthroughStep),
            _ => Err(serde::de::Error::custom(format_args!("unknown Node type {tag}"))),
        }
    }
}
