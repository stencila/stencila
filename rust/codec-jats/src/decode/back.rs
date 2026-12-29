use super::DecodeContext;

use itertools::Itertools;
use roxmltree::Node;

use stencila_codec::stencila_schema::{
    Article, Author, Block, CreativeWorkType, Date, Inline, IntegerOrString, Organization,
    OrganizationOptions, Person, PersonOrOrganization, PostalAddressOrString,
    PropertyValueOrString, Reference, ReferenceOptions, Section, SectionType, StringOrNumber,
};
use stencila_codec_biblio::decode::text_to_reference;
use stencila_codec_utils::strip_doi_prefix;

use crate::decode::{
    body::{decode_blocks, decode_sec},
    front::{decode_notes, push_identifier},
};

use super::{
    body::decode_inlines,
    names::{decode_collab, decode_person_name, is_name_element},
    utilities::{
        XLINK, extend_path, integer_or_string, non_empty_text_deep, record_attrs_lost,
        record_node_lost,
    },
};

/// Decode the `<back>` of an `<article>`
pub(super) fn decode_back(
    path: &str,
    node: &Node,
    article: &mut Article,
    losses: &mut DecodeContext,
) {
    for child in node.children() {
        let tag = child.tag_name().name();
        let child_path = extend_path(path, tag);
        match tag {
            "ack" => {
                let section = decode_ack(&child_path, &child, losses);
                article.content.push(section);
            }
            "app-group" => {
                let sections = decode_app_group(&child_path, &child, losses);
                article.content.extend(sections);
            }
            "notes" => decode_notes(&child_path, &child, article, losses),
            "ref-list" => decode_ref_list(&child_path, &child, losses),
            "fn-group" => {
                let mut blocks = decode_blocks(path, std::iter::once(child), losses, 1);
                article.content.append(&mut blocks);
            }
            "sec" => {
                let mut blocks = decode_sec(&child_path, &child, losses, 1);
                article.content.append(&mut blocks);
            }
            _ => record_node_lost(path, &child, losses),
        };
    }
}

/// Decode an `<ack>` (acknowledgements section)
fn decode_ack(path: &str, node: &Node, losses: &mut DecodeContext) -> Block {
    let id = node.attribute("id").map(String::from);

    record_attrs_lost(path, node, ["id"], losses);

    let content = decode_blocks(path, node.children(), losses, 1);

    Block::Section(Section {
        id,
        section_type: Some(SectionType::Acknowledgements),
        content,
        ..Default::default()
    })
}

/// Decode an `<app-group>` (appendix group)
fn decode_app_group(path: &str, node: &Node, losses: &mut DecodeContext) -> Vec<Block> {
    record_attrs_lost(path, node, [], losses);

    let mut secs = Vec::new();

    for child in node.children() {
        let tag = child.tag_name().name();
        let child_path = extend_path(path, tag);
        match tag {
            "app" | "sec" => {
                let block = decode_app(&child_path, &child, losses);
                secs.push(block);
            }
            _ => record_node_lost(path, &child, losses),
        };
    }

    secs
}

/// Decode an `<app>` (appendix) or a `<sec>` in  an `<app-group>`
fn decode_app(path: &str, node: &Node, losses: &mut DecodeContext) -> Block {
    let id = node.attribute("id").map(String::from);

    record_attrs_lost(path, node, ["id"], losses);

    let content = decode_blocks(path, node.children(), losses, 1);

    Block::Section(Section {
        id,
        section_type: Some(SectionType::Appendix),
        content,
        ..Default::default()
    })
}

/// Decode an `<ref-list>` element
///
/// # Bibliographic reference contract
///
/// A JATS citation is flat: it spells the title of a work, the title of the
/// journal or book containing it, and the volume and issue of that container,
/// as siblings. A [`Reference`] is nested. Both sides of this codec follow one
/// mapping between the two so that nothing is written by one and then not read
/// by the other:
///
/// | JATS                              | Schema                              |
/// |-----------------------------------|-------------------------------------|
/// | `@publication-type`               | `workType`                          |
/// | `article-title`, `chapter-title`  | `title`                             |
/// | `source`, with a title present    | `isPartOf.title`                    |
/// | `source`, with no title           | `title`                             |
/// | `volume`, `issue`                 | container's, else the reference's    |
/// | `fpage`, `lpage`, `page-range`    | the reference's                     |
/// | `person-group[@type='editor']`    | container's for a book, else the reference's |
/// | `publisher-name`, `publisher-loc` | container's `publisher`, else the reference's |
/// | `edition`                         | `version`                           |
/// | `pub-id[@pub-id-type='doi']`      | `doi`                               |
/// | other `pub-id`, `elocation-id`    | `identifiers`, keyed by their type  |
/// | `ext-link`, `uri`                 | `url`                               |
///
/// Fields decoded from elements are authoritative. Parsing the text of a
/// citation only fills in fields that no element supplied, and the text itself
/// is kept only when the reference can not be rendered without it.
///
/// A `<ref-list>` may be in a section or appendix as well as in the back
/// matter, and may be nested within another. Wherever they are, the references
/// are added to those of the article being decoded, in document order.
pub(super) fn decode_ref_list(path: &str, ref_list: &Node, losses: &mut DecodeContext) {
    record_attrs_lost(path, ref_list, [], losses);

    for ref_elem in ref_list.children() {
        match ref_elem.tag_name().name() {
            "ref" => {}
            "ref-list" => {
                decode_ref_list(&extend_path(path, "ref-list"), &ref_elem, losses);
                continue;
            }
            _ => {
                record_node_lost(path, &ref_elem, losses);
                continue;
            }
        }

        let ref_path = &extend_path(path, "ref");
        record_attrs_lost(ref_path, &ref_elem, ["id"], losses);

        // A reference without an id can not be the target of a citation, but
        // is still part of the bibliography
        let id = ref_elem.attribute("id");

        // The <ref> may have <citation>, <element-citation> and/or
        // <mixed-citation> elements within it, or those elements may be nested
        // within a <citation-alternatives>. The most structured of them is used
        // for the fields of the reference and, when a different one has richer
        // raw text, that text is used to fill in any fields that are missing.
        let citations = ref_elem
            .descendants()
            .filter(|elem| {
                matches!(
                    elem.tag_name().name(),
                    "element-citation" | "citation" | "nlm-citation" | "mixed-citation"
                )
            })
            .collect_vec();

        // The deprecated <nlm-citation> is as structured as an <element-citation>
        let structured = [
            "element-citation",
            "nlm-citation",
            "citation",
            "mixed-citation",
        ]
        .iter()
        .find_map(|tag| citations.iter().find(|elem| elem.has_tag_name(*tag)));

        let Some(structured) = structured.copied() else {
            losses.add(ref_path.clone());
            continue;
        };

        // A <mixed-citation> keeps the punctuation and labelling that a text
        // parser needs, so is preferred as the source of raw citation text
        let raw_text = citations
            .iter()
            .find(|elem| elem.tag_name().name() == "mixed-citation")
            .copied()
            .unwrap_or(structured);

        // Report any citation that contributes neither fields nor text
        for other in citations
            .iter()
            .filter(|elem| **elem != structured && **elem != raw_text)
        {
            record_node_lost(ref_path, other, losses);
        }

        // Report the citation against its own path, rather than that of the
        // surrounding <ref>
        let citation_path = &extend_path(ref_path, structured.tag_name().name());
        let reference = decode_citation(citation_path, id, &structured, &raw_text, losses);
        losses.references.push(reference);
    }
}

/// The bibliographic fields that the children of a citation element can supply
///
/// These are collected before being assembled into a [`Reference`] because
/// where a field belongs depends upon fields that may only be seen later. In
/// particular, whether the citation has a title of its own decides whether
/// `<source>` is the title of the reference or of a container that the volume,
/// issue and publisher then also belong to.
#[derive(Default)]
struct CitationFields {
    work_type: Option<CreativeWorkType>,
    doi: Option<String>,
    url: Option<String>,
    authors: Vec<Author>,
    editors: Vec<Person>,
    date: Option<Date>,
    title: Option<Vec<Inline>>,
    title_kind: CitationTitleKind,
    source: Option<Vec<Inline>>,
    volume_number: Option<IntegerOrString>,
    issue_number: Option<IntegerOrString>,
    page_start: Option<IntegerOrString>,
    page_end: Option<IntegerOrString>,
    pagination: Option<String>,
    version: Option<StringOrNumber>,
    publisher_name: Option<String>,
    publisher_location: Option<String>,
    identifiers: Option<Vec<PropertyValueOrString>>,
    /// A translation of the title, which is only used if there is no title
    trans_title: Option<Vec<Inline>>,
}

/// How an explicit citation title relates to its source
#[derive(Clone, Copy, Default)]
enum CitationTitleKind {
    /// The title is the primary cited work, such as an article
    #[default]
    Work,
    /// The title is a part of a book, such as a chapter
    BookPart,
}

/// Map a citation's `publication-type` to the type of work referenced
fn work_type(publication_type: &str, title_kind: CitationTitleKind) -> Option<CreativeWorkType> {
    Some(match publication_type {
        "journal" | "preprint" | "eprint" => CreativeWorkType::Article,
        "book" => match title_kind {
            CitationTitleKind::Work => CreativeWorkType::Book,
            CitationTitleKind::BookPart => CreativeWorkType::Chapter,
        },
        "data" | "database" => CreativeWorkType::Dataset,
        "report" => CreativeWorkType::Report,
        "thesis" => CreativeWorkType::Thesis,
        "software" => CreativeWorkType::SoftwareApplication,
        "webpage" | "website" | "web" => CreativeWorkType::WebPage,
        _ => return None,
    })
}

/// Decode a `<citation>`, `<element-citation>`, `<nlm-citation>` or
/// `<mixed-citation>` element
///
/// `text_node` is the citation element to fall back to for raw citation text.
/// It is usually `node` itself but, when a `<citation-alternatives>` pairs a
/// structured citation with a `<mixed-citation>`, it is the latter because it
/// retains the punctuation that text parsing needs.
///
/// Fields decoded from the XML are authoritative: text parsing is only used to
/// fill in fields that no element supplied.
fn decode_citation(
    path: &str,
    id: Option<&str>,
    node: &Node,
    text_node: &Node,
    losses: &mut DecodeContext,
) -> Reference {
    // An <nlm-citation> states its type as a `citation-type`
    record_attrs_lost(path, node, ["publication-type", "citation-type"], losses);

    let mut fields = CitationFields::default();
    for child in node.children() {
        if !child.is_element() {
            // Text between elements of a mixed citation is punctuation and
            // labelling that is regenerated when encoding
            continue;
        }
        decode_citation_child(path, &child, &mut fields, losses);
    }

    if let Some((attribute, publication_type)) = ["publication-type", "citation-type"]
        .into_iter()
        .find_map(|attribute| Some((attribute, node.attribute(attribute)?)))
    {
        fields.work_type = work_type(publication_type, fields.title_kind);
        // A type that says the work is of no particular type is not a loss
        if fields.work_type.is_none()
            && !matches!(publication_type, "other" | "miscellaneous" | "unknown" | "")
        {
            losses.add(format!("{path}/@{attribute}"));
        }
    }

    // A translated title is only the title of the reference if there is no
    // title in the original language
    if let Some(trans_title) = fields.trans_title.take() {
        if fields.title.is_none() {
            fields.title = Some(trans_title);
        } else {
            losses.add(extend_path(path, "trans-title"));
        }
    }

    let mut reference = assemble_reference(id, fields);

    // Fields that no element supplied may still be recoverable from the text of
    // the citation, which for a <mixed-citation> is a complete rendering of the
    // reference. Nothing already decoded is overwritten by the weaker result.
    let text = citation_text(text_node);

    if !text.is_empty() {
        let mut parsed = text_to_reference(&text);
        parsed.date = parsed
            .date
            .and_then(|date| publication_date(date, text_node));
        if reference.authors.is_none() || reference.title.is_none() {
            fill_missing(&mut reference, parsed);
        } else {
            // Parsing citation prose is heuristic. When the structured
            // citation already has its defining fields, only accept values
            // whose textual forms have unambiguous parsers; otherwise prose
            // such as a URL can be mistaken for a container title or page.
            reference.doi = reference.doi.take().or(parsed.doi);
            reference.date = reference.date.take().or(parsed.date);
            reference.url = reference.url.take().or(parsed.url);
        }
    }

    reference
}

/// Whether an element of a citation only formats the text that is within it
fn is_inline_formatting(node: &Node) -> bool {
    matches!(
        node.tag_name().name(),
        "bold"
            | "italic"
            | "monospace"
            | "named-content"
            | "overline"
            | "roman"
            | "sans-serif"
            | "sc"
            | "styled-content"
            | "sub"
            | "sup"
            | "underline"
    )
}

/// Check that a date parsed from the text of a citation is its publication date
///
/// Text parsing takes a number that looks like a year from anywhere in the text,
/// including from a title, a page, or the date that a web page was accessed. If
/// that is where the date is from, then returns the first year in the citation
/// that is not from any of those, if there is one.
fn publication_date(date: Date, node: &Node) -> Option<Date> {
    let years = publication_years(node);
    if years.iter().any(|year| date.value.starts_with(year)) {
        return Some(date);
    }
    years.into_iter().next().map(Date::new)
}

/// Find the years in a citation that could be the year of publication
///
/// Only looks in dates and in text that is not marked up as some other field.
fn publication_years(node: &Node) -> Vec<String> {
    fn collect(node: &Node, text: &mut String) {
        for child in node.children() {
            if child.is_text() {
                text.push_str(child.text().unwrap_or_default());
            } else if is_inline_formatting(&child) {
                collect(&child, text);
            } else if child.is_element() {
                text.push(' ');
                if matches!(child.tag_name().name(), "date" | "year") {
                    collect(&child, text);
                    text.push(' ');
                }
            }
        }
    }
    let mut text = String::new();
    collect(node, &mut text);

    const MONTHS: [&str; 12] = [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ];
    let mut years = Vec::new();
    // Whether within a phrase such as "accessed on 3 May 2020"
    let mut is_access_date = false;
    for word in text.split_whitespace() {
        let lower = word
            .trim_matches(|char: char| !char.is_alphanumeric())
            .to_lowercase();
        if matches!(
            lower.as_str(),
            "accessed" | "retrieved" | "cited" | "viewed" | "visited"
        ) {
            is_access_date = true;
            continue;
        }

        let word_years = years_in(word);
        if is_access_date {
            is_access_date = word_years.is_empty()
                && (lower.chars().all(|char| char.is_ascii_digit())
                    || matches!(lower.as_str(), "on" | "date")
                    || MONTHS.iter().any(|month| lower.starts_with(month)));
            if !word_years.is_empty() {
                continue;
            }
        }
        years.extend(word_years);
    }
    years
}

/// Find the years in a word, which may also have other numbers and punctuation
/// in it, e.g. `2004;12:1999-2005`
fn years_in(word: &str) -> Vec<String> {
    let lower = word.to_lowercase();
    if lower.contains("://") || lower.contains("doi") || lower.starts_with("10.") {
        return Vec::new();
    }

    let mut years = Vec::new();
    let mut before = None;
    let mut rest = word;
    while let Some(start) = rest.find(|char: char| char.is_ascii_digit()) {
        before = rest[..start].chars().next_back().or(before);
        let number = &rest[start..];
        let end = number
            .find(|char: char| !char.is_ascii_digit())
            .unwrap_or(number.len());
        let (number, after) = number.split_at(end);

        // A number after a colon or dash is a page, or part of an identifier
        let is_separate = !before.is_some_and(|char| {
            char.is_alphabetic() || matches!(char, ':' | '-' | '\u{2010}'..='\u{2015}' | '/' | '_')
        });
        if is_separate
            && number.len() == 4
            && number
                .parse()
                .is_ok_and(|year: u32| (1200..=2050).contains(&year))
        {
            years.push(number.to_string());
        }

        before = number.chars().next_back();
        rest = after;
    }
    years
}

/// Get the text of a citation, for parsing
///
/// The text within inline formatting is joined as it is, so that markup within
/// a word (e.g. `<italic>Guideline</italic>s`) does not split it. The text of
/// each bibliographic field (e.g. `<surname>` and `<given-names>`) is kept
/// apart, because a structured citation may have no whitespace between them,
/// but not from punctuation that surrounds the field.
///
/// People other than authors are left out, because names parsed from the text
/// are taken to be those of the authors.
fn citation_text(node: &Node) -> String {
    fn collect(node: &Node, text: &mut String) {
        for child in node.children() {
            if child.is_text() {
                text.push_str(child.text().unwrap_or_default());
            } else if child.has_tag_name("person-group")
                && !matches!(
                    PersonGroupRole::parse(child.attribute("person-group-type")),
                    Some((PersonGroupRole::Authors, ..))
                )
            {
                continue;
            } else if child.is_element() {
                let is_field = !is_inline_formatting(&child);
                if is_field {
                    text.push(' ');
                }
                collect(&child, text);
                if is_field {
                    text.push(' ');
                }
            }
        }
    }

    let mut text = String::new();
    collect(node, &mut text);

    let mut normalized = String::with_capacity(text.len());
    for word in text.split_whitespace() {
        let is_punctuation = word.starts_with([',', '.', ';', ':', ')']);
        if !normalized.is_empty() && !is_punctuation && !normalized.ends_with('(') {
            normalized.push(' ');
        }
        normalized.push_str(word);
    }
    normalized
}

/// The role of the people in a `<person-group>`, as far as a [`Reference`] can
/// represent it
#[derive(Clone, Copy, PartialEq, Eq)]
enum PersonGroupRole {
    Authors,
    Editors,
}

impl PersonGroupRole {
    /// Parse a `person-group-type`, which is author when absent
    ///
    /// Returns the role, and whether the type is exactly that role rather than
    /// a more specific variant of it (e.g. `guest-editor`). Other types, such
    /// as `translator` and `inventor`, have no equivalent.
    fn parse(value: Option<&str>) -> Option<(Self, bool)> {
        Some(match value {
            None | Some("author") => (Self::Authors, true),
            Some("allauthors" | "contrib-author") => (Self::Authors, false),
            Some("editor") => (Self::Editors, true),
            Some("guest-editor") => (Self::Editors, false),
            Some(_) => return None,
        })
    }
}

/// Decode one child element of a citation element into [`CitationFields`]
fn decode_citation_child(
    path: &str,
    child: &Node,
    fields: &mut CitationFields,
    losses: &mut DecodeContext,
) {
    let tag = child.tag_name().name();
    let child_path = &extend_path(path, tag);

    let text = || non_empty_text_deep(child);

    match tag {
        _ if is_name_element(tag) => {
            if let Some(person) = decode_person_name(child_path, child, losses) {
                fields.authors.push(Author::Person(person));
            }
        }
        "collab" => {
            // A collaboration is a group, rather than a person, that authored
            // the work
            if let Some(author) = decode_citation_collab(child_path, child, losses) {
                fields.authors.push(author);
            }
        }
        "etal" => {
            // There is no way to represent "and others" without fabricating
            // the people that it stands for
            record_attrs_lost(child_path, child, [], losses);
            losses.add(child_path.clone());
        }
        "person-group" => {
            // People in a role that a reference has no property for are lost,
            // rather than being made authors or editors
            let Some((role, exact)) = PersonGroupRole::parse(child.attribute("person-group-type"))
            else {
                record_node_lost(path, child, losses);
                return;
            };
            record_attrs_lost(
                child_path,
                child,
                exact.then_some("person-group-type"),
                losses,
            );

            for grandchild in child.children() {
                if !grandchild.is_element() {
                    continue;
                }
                let grandchild_tag = grandchild.tag_name().name();
                let grandchild_path = &extend_path(child_path, grandchild_tag);
                match grandchild_tag {
                    _ if is_name_element(grandchild_tag) => {
                        let Some(person) = decode_person_name(grandchild_path, &grandchild, losses)
                        else {
                            continue;
                        };
                        match role {
                            PersonGroupRole::Authors => fields.authors.push(Author::Person(person)),
                            PersonGroupRole::Editors => fields.editors.push(person),
                        }
                    }
                    "collab" if role == PersonGroupRole::Authors => {
                        if let Some(author) =
                            decode_citation_collab(grandchild_path, &grandchild, losses)
                        {
                            fields.authors.push(author);
                        }
                    }
                    "etal" => losses.add(grandchild_path.clone()),
                    _ => record_node_lost(child_path, &grandchild, losses),
                }
            }
        }
        "article-title" => {
            record_attrs_lost(child_path, child, [], losses);
            fields.title = Some(decode_inlines(child_path, child.children(), losses));
        }
        "trans-title" => {
            record_attrs_lost(child_path, child, [], losses);
            fields.trans_title = Some(decode_inlines(child_path, child.children(), losses));
        }
        "chapter-title" | "part-title" | "data-title" => {
            record_attrs_lost(child_path, child, [], losses);
            fields.title = Some(decode_inlines(child_path, child.children(), losses));
            fields.title_kind = CitationTitleKind::BookPart;
        }
        "source" => {
            record_attrs_lost(child_path, child, [], losses);
            fields.source = Some(decode_inlines(child_path, child.children(), losses));
        }
        "year" => {
            record_attrs_lost(child_path, child, ["iso-8601-date"], losses);
            // eLife supplies the same ISO year for distinct works cited as
            // e.g. 2014a and 2014b. Keep that distinction in the bibliography.
            let year = text();
            let iso = child.attribute("iso-8601-date");
            let disambiguated = year.as_deref().is_some_and(|value| {
                value.len() == 5
                    && value.as_bytes()[..4].iter().all(u8::is_ascii_digit)
                    && value.as_bytes()[4].is_ascii_alphabetic()
            });
            fields.date = if disambiguated {
                year
            } else {
                iso.map(String::from).or(year)
            }
            .map(Date::new);
        }
        "volume" | "issue" | "fpage" | "lpage" | "page-range" | "edition" | "publisher-name"
        | "publisher-loc" => {
            record_attrs_lost(child_path, child, [], losses);
            let Some(value) = text() else { return };
            match tag {
                "volume" => fields.volume_number = Some(integer_or_string(&value)),
                "issue" => fields.issue_number = Some(integer_or_string(&value)),
                "fpage" => fields.page_start = Some(integer_or_string(&value)),
                "lpage" => fields.page_end = Some(integer_or_string(&value)),
                "page-range" => fields.pagination = Some(value),
                "edition" => fields.version = Some(StringOrNumber::String(value)),
                "publisher-name" => fields.publisher_name = Some(value),
                _ => fields.publisher_location = Some(value),
            }
        }
        "elocation-id" => {
            // An electronic location identifier stands in for a page range but
            // is an identifier, not a page, so is kept as one
            record_attrs_lost(child_path, child, [], losses);
            if let Some(value) = text() {
                push_identifier(
                    &mut fields.identifiers,
                    Some("elocation-id".to_string()),
                    None,
                    &value,
                );
            }
        }
        // PLOS uses <object-id pub-id-type="pmid"> in mixed citations.
        "pub-id" | "object-id" if tag == "pub-id" || child.has_attribute("pub-id-type") => {
            record_attrs_lost(child_path, child, ["pub-id-type", "specific-use"], losses);
            let Some(value) = text() else { return };
            match child.attribute("pub-id-type") {
                Some(id_type) if id_type.eq_ignore_ascii_case("doi") => {
                    fields.doi = Some(strip_doi_prefix(&value))
                }
                property_id => push_identifier(
                    &mut fields.identifiers,
                    property_id.map(String::from),
                    child.attribute("specific-use").map(String::from),
                    &value,
                ),
            }
        }
        "ext-link" | "uri" => {
            record_attrs_lost(child_path, child, ["ext-link-type", "href"], losses);
            let url = child
                .attribute((XLINK, "href"))
                .or_else(|| child.attribute("href"))
                .map(str::trim)
                .filter(|url| !url.is_empty())
                .map(String::from)
                .or_else(text);
            if fields.url.is_none() {
                fields.url = url;
            }
        }
        "comment" => {
            // Comments are often just a label for a following identifier, such
            // as "doi:", which is regenerated when encoding
            record_attrs_lost(child_path, child, [], losses);
            let content = child
                .descendants()
                .filter_map(|node| node.text())
                .join(" ")
                .trim()
                .to_string();
            if !content.is_empty() && !content.ends_with(':') {
                losses.add(child_path.clone());
            }
        }
        _ => record_node_lost(path, child, losses),
    }
}

/// Assemble the fields decoded from a citation into a [`Reference`]
///
/// Metadata of the container that the referenced work is part of, such as the
/// volume and issue of the journal that an article appeared in, is placed on
/// `isPartOf`. When the citation is of a whole work, so that `<source>` is the
/// title of the reference itself, that metadata stays on the reference.
fn assemble_reference(id: Option<&str>, fields: CitationFields) -> Reference {
    let CitationFields {
        work_type,
        doi,
        url,
        authors,
        editors,
        date,
        mut title,
        title_kind,
        source,
        volume_number,
        issue_number,
        page_start,
        page_end,
        pagination,
        version,
        publisher_name,
        publisher_location,
        identifiers,
        trans_title: _,
    } = fields;

    let authors = (!authors.is_empty()).then_some(authors);
    let mut editors = (!editors.is_empty()).then_some(editors);

    // A citation can name where a work was published without naming its
    // publisher, so the location alone is enough to record one
    let publisher = (publisher_name.is_some() || publisher_location.is_some()).then(|| {
        PersonOrOrganization::Organization(Organization {
            name: publisher_name,
            options: Box::new(OrganizationOptions {
                address: publisher_location.map(PostalAddressOrString::String),
                ..Default::default()
            }),
            ..Default::default()
        })
    });

    let mut reference = Reference {
        id: id.map(String::from),
        work_type,
        doi,
        authors,
        date,
        url,
        options: Box::new(ReferenceOptions {
            page_start,
            page_end,
            pagination,
            version,
            identifiers,
            ..Default::default()
        }),
        ..Default::default()
    };

    match source {
        // A whole journal, book or other work is being referenced
        Some(source) if title.is_none() => {
            reference.title = Some(source);
            reference.options.editors = editors;
            reference.options.publisher = publisher;
            reference.options.volume_number = volume_number;
            reference.options.issue_number = issue_number;
        }
        // A part of a container work is being referenced
        Some(source) => {
            reference.title = title;
            reference.is_part_of = Some(Box::new(Reference {
                work_type: Some(match title_kind {
                    CitationTitleKind::Work => CreativeWorkType::Periodical,
                    CitationTitleKind::BookPart => CreativeWorkType::Book,
                }),
                title: Some(source),
                options: Box::new(ReferenceOptions {
                    // Editors of a book edited the container, not the chapter,
                    // so are taken from the reference itself
                    editors: matches!(title_kind, CitationTitleKind::BookPart)
                        .then(|| editors.take())
                        .flatten(),
                    publisher,
                    volume_number,
                    issue_number,
                    ..Default::default()
                }),
                ..Default::default()
            }));
            reference.options.editors = editors;
        }
        None => {
            reference.title = title.take();
            reference.options.editors = editors;
            reference.options.publisher = publisher;
            reference.options.volume_number = volume_number;
            reference.options.issue_number = issue_number;
        }
    }

    reference
}

/// Fill fields that a citation's elements did not supply from a reference
/// parsed from the citation's text
///
/// Only empty fields are filled: a field decoded from an element is always more
/// reliable than one recovered by parsing text.
fn fill_missing(reference: &mut Reference, parsed: Reference) {
    let Reference {
        work_type,
        doi,
        authors,
        date,
        title,
        is_part_of,
        url,
        options,
        ..
    } = parsed;

    reference.work_type = reference.work_type.or(work_type);
    reference.doi = reference.doi.take().or(doi);
    reference.authors = reference.authors.take().or(authors);
    reference.date = reference.date.take().or(date);
    reference.title = reference.title.take().or(title);
    reference.is_part_of = reference.is_part_of.take().or(is_part_of);
    reference.url = reference.url.take().or(url);

    let ReferenceOptions {
        editors,
        publisher,
        volume_number,
        issue_number,
        page_start,
        page_end,
        pagination,
        version,
        text,
        ..
    } = *options;

    let reference_options = &mut reference.options;
    reference_options.editors = reference_options.editors.take().or(editors);
    reference_options.publisher = reference_options.publisher.take().or(publisher);
    reference_options.volume_number = reference_options.volume_number.take().or(volume_number);
    reference_options.issue_number = reference_options.issue_number.take().or(issue_number);
    reference_options.page_start = reference_options.page_start.take().or(page_start);
    reference_options.page_end = reference_options.page_end.take().or(page_end);
    reference_options.pagination = reference_options.pagination.take().or(pagination);
    reference_options.version = reference_options.version.take().or(version);

    // The raw text is only worth keeping when the reference can not be
    // rendered from its fields, which without a title it can not. When it is
    // kept, it is encoded as an alternative to, not as well as, those fields.
    if reference.title.is_none() {
        reference_options.text = reference_options.text.take().or(text);
    }
}

/// Decode a `<collab>` in a citation as an author
///
/// The members of a collaboration are not part of a citation, so are lost.
fn decode_citation_collab(path: &str, node: &Node, losses: &mut DecodeContext) -> Option<Author> {
    let (name, groups) = decode_collab(path, node, losses);
    for group in groups {
        record_node_lost(path, &group, losses);
    }

    Some(Author::Organization(Organization {
        name: Some(name?),
        ..Default::default()
    }))
}
