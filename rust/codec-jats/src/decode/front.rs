use super::DecodeContext;

use std::collections::{BTreeMap, BTreeSet};

use roxmltree::{NS_XML_URI, Node};
use stencila_codec_text_trait::to_text;

use stencila_codec::stencila_schema::{
    Array, Article, ArticleOptions, Author, AuthorRole, AuthorRoleName, Block, ContactPoint,
    CreativeWorkVariant, CreativeWorkVariantOrString, DateTime, GrantOrMonetaryGrant, Heading,
    MonetaryGrant, Object, Organization, OrganizationOptions, Periodical, Person, PersonOptions,
    PersonOrOrganization, PostalAddressOrString, Primitive, PropertyValue, PropertyValueOptions,
    PropertyValueOrString, PublicationIssue, PublicationVolume, Section, SectionType,
    StringOrNumber, ThingVariant, shortcuts::p,
};

use super::{
    body::{decode_blocks, decode_inlines, section_type},
    names::{decode_collab, decode_person_name, is_name_element},
    utilities::{
        XLINK, extend_path, integer_or_string, non_empty_text, non_empty_text_deep,
        record_attrs_lost, record_node_lost,
    },
};
use stencila_codec_utils::{strip_doi_prefix, strip_ror_prefix};

/// Decode the `<front>` of an `<article>`
///
/// Recursively descends into the frontmatter, setting or adding to, properties of the
/// Stencila [`Article`]. An easier approach could be to use XPath as we did in Encoda
/// (https://github.com/stencila/encoda/blob/7dd7b143d0edcafa67cab96bf21dc3c077613fcc/src/codecs/jats/index.ts#L377)
/// However, the approach used here has the advantage of allowing us to enumerate tags
/// and attributes that are not handled (via `losses`).
pub(super) fn decode_front(
    path: &str,
    node: &Node,
    article: &mut Article,
    losses: &mut DecodeContext,
) {
    for child in node.children() {
        let tag = child.tag_name().name();
        let child_path = extend_path(path, tag);
        match tag {
            "journal-meta" => decode_journal_meta(&child_path, &child, article, losses),
            "article-meta" => decode_article_meta(&child_path, &child, article, losses),
            "notes" => decode_notes(&child_path, &child, article, losses),
            _ => record_node_lost(path, &child, losses),
        };
    }
}

/// Get the normalized publication format of an element
///
/// JATS spells the same distinction as either `pub-type` (`ppub`, `epub`) or
/// `publication-format` (`print`, `electronic`). Both are normalized to the
/// `pub-type` form because that is what is emitted again.
fn publication_format(node: &Node) -> Option<String> {
    let format = node
        .attribute("pub-type")
        .or_else(|| node.attribute("publication-format"))?;

    Some(
        match format {
            "electronic" => "epub",
            "print" => "ppub",
            format => format,
        }
        .to_string(),
    )
}

/// Add a typed identifier to a list of identifiers
///
/// An identifier without a type has no property to attach the type to, so is
/// added as a plain string.
pub(super) fn push_identifier(
    identifiers: &mut Option<Vec<PropertyValueOrString>>,
    property_id: Option<String>,
    name: Option<String>,
    value: &str,
) {
    let item = match property_id {
        Some(property_id) => PropertyValueOrString::PropertyValue(PropertyValue {
            property_id: Some(property_id),
            value: Primitive::String(value.to_string()),
            options: Box::new(PropertyValueOptions {
                name,
                ..Default::default()
            }),
            ..Default::default()
        }),
        None => PropertyValueOrString::String(value.to_string()),
    };

    identifiers.get_or_insert_default().push(item);
}

/// Decode a `<journal-meta>` tag to properties on an [`Article`]
///
/// All of the journal's own metadata is collected into a single [`Periodical`]
/// so that identifiers and ISSNs are not overwritten by whichever element
/// happens to come last.
fn decode_journal_meta(path: &str, node: &Node, article: &mut Article, losses: &mut DecodeContext) {
    record_attrs_lost(path, node, [], losses);

    let mut periodical = Periodical::default();
    let mut decoded = false;

    for child in node.children() {
        let tag = child.tag_name().name();
        let child_path = extend_path(path, tag);
        match tag {
            "journal-id" => {
                decoded |= decode_journal_id(&child_path, &child, &mut periodical, losses)
            }
            "issn" | "issn-l" => {
                decoded |= decode_issn(&child_path, &child, &mut periodical, losses)
            }
            "journal-title-group" => {
                decoded |= decode_journal_title_group(&child_path, &child, &mut periodical, losses)
            }
            "journal-title" => {
                decoded |= decode_journal_title(&child_path, &child, &mut periodical, losses)
            }
            "abbrev-journal-title" => {
                decoded |= decode_abbrev_journal_title(&child_path, &child, &mut periodical, losses)
            }
            "publisher" => decode_publisher(&child_path, &child, article, losses),
            "custom-meta-group" => decode_custom_meta_group(&child_path, &child, losses),
            _ => record_node_lost(path, &child, losses),
        };
    }

    if decoded {
        article.options.is_part_of = Some(CreativeWorkVariant::Periodical(periodical));
    }
}

/// Decode a `<journal-title-group>` element
fn decode_journal_title_group(
    path: &str,
    node: &Node,
    periodical: &mut Periodical,
    losses: &mut DecodeContext,
) -> bool {
    record_attrs_lost(path, node, [], losses);

    let mut decoded = false;
    for child in node.children() {
        let tag = child.tag_name().name();
        let child_path = extend_path(path, tag);
        match tag {
            "journal-title" => {
                decoded |= decode_journal_title(&child_path, &child, periodical, losses)
            }
            "abbrev-journal-title" => {
                decoded |= decode_abbrev_journal_title(&child_path, &child, periodical, losses)
            }
            _ => record_node_lost(path, &child, losses),
        };
    }

    decoded
}

/// Decode a `<journal-title>` element
fn decode_journal_title(
    path: &str,
    node: &Node,
    periodical: &mut Periodical,
    losses: &mut DecodeContext,
) -> bool {
    record_attrs_lost(path, node, [], losses);

    let Some(name) = non_empty_text(node) else {
        return false;
    };

    periodical.name = Some(name);

    true
}

/// Decode an `<abbrev-journal-title>` element
///
/// An abbreviated title is an alternate name for the periodical. It is dropped
/// when it is the same as the primary title (as it is for preprint servers).
fn decode_abbrev_journal_title(
    path: &str,
    node: &Node,
    periodical: &mut Periodical,
    losses: &mut DecodeContext,
) -> bool {
    record_attrs_lost(path, node, ["abbrev-type"], losses);

    let Some(name) = non_empty_text(node) else {
        return false;
    };

    if periodical.name.as_ref() == Some(&name) {
        return false;
    }

    let alternate_names = periodical.options.alternate_names.get_or_insert_default();
    if !alternate_names.contains(&name) {
        alternate_names.push(name);
    }

    true
}

/// Decode a `<journal-id>` element
fn decode_journal_id(
    path: &str,
    node: &Node,
    periodical: &mut Periodical,
    losses: &mut DecodeContext,
) -> bool {
    let id_type = node.attribute("journal-id-type").map(String::from);

    record_attrs_lost(path, node, ["journal-id-type"], losses);

    let Some(value) = non_empty_text(node) else {
        return false;
    };

    if id_type.as_deref().map(str::to_lowercase).as_deref() == Some("doi") {
        periodical.doi = Some(strip_doi_prefix(&value));
    } else {
        push_identifier(
            &mut periodical.options.identifiers,
            id_type,
            None,
            value.as_str(),
        );
    }

    true
}

/// Decode an `<issn>` or `<issn-l>` element
///
/// The values go in `Periodical.issns`, which does not distinguish print from
/// electronic. So that the distinction survives, an ISSN with a publication
/// format also gets a typed identifier, and a linking ISSN is only an
/// identifier.
fn decode_issn(
    path: &str,
    node: &Node,
    periodical: &mut Periodical,
    losses: &mut DecodeContext,
) -> bool {
    let format = publication_format(node);

    record_attrs_lost(path, node, ["pub-type", "publication-format"], losses);

    let Some(value) = non_empty_text(node) else {
        return false;
    };

    if node.has_tag_name("issn-l") {
        push_identifier(
            &mut periodical.options.identifiers,
            Some("issn-l".to_string()),
            None,
            &value,
        );
        return true;
    }

    let issns = periodical.options.issns.get_or_insert_default();
    if !issns.contains(&value) {
        issns.push(value.clone());
    }

    if let Some(format) = format {
        push_identifier(
            &mut periodical.options.identifiers,
            Some(["issn-", &format].concat()),
            None,
            &value,
        );
    }

    true
}

/// Decode a `<publisher>` element
fn decode_publisher(path: &str, node: &Node, article: &mut Article, losses: &mut DecodeContext) {
    record_attrs_lost(path, node, [], losses);

    let mut name = None;
    let mut address = None;
    for child in node.children() {
        match child.tag_name().name() {
            "publisher-name" if name.is_none() => name = non_empty_text_deep(&child),
            "publisher-loc" if address.is_none() => {
                address = non_empty_text_deep(&child).map(PostalAddressOrString::String)
            }
            _ => record_node_lost(path, &child, losses),
        }
    }

    article.options.publisher = Some(PersonOrOrganization::Organization(Organization {
        name,
        options: Box::new(OrganizationOptions {
            address,
            ..Default::default()
        }),
        ..Default::default()
    }));
}

/// Publication metadata from `<article-meta>` that has no first-class schema
/// property
///
/// Retained as structured values in `Article.extra` so that it survives a round
/// trip. See `Article::to_jats` for how each is emitted again.
#[derive(Default)]
struct ArticleMetaExtra {
    /// Every `<pub-date>`
    pub_dates: Vec<PubDate>,

    /// Every `<history>` `<date>` as a `(date-type, ISO 8601 date)` pair
    history_dates: Vec<(Option<String>, String)>,

    /// The events of a `<pub-history>`
    pub_history: Vec<Object>,

    /// Portable `<self-uri>` links
    resources: Vec<Object>,

    /// The `<copyright-statement>`, `<copyright-year>` and `<copyright-holder>`
    copyright: Vec<(&'static str, String)>,

    /// The URL and prose of each `<license>`
    ///
    /// The prose can state restrictions that the license URL alone does not
    /// convey, so has to stay with the license that it is about.
    licenses: Vec<(Option<String>, Option<String>)>,

    /// Footnotes and correspondence in `<author-notes>`
    author_notes: Vec<Object>,

    /// The first `<volume>` of the article
    volume: Option<PublicationVolume>,

    /// The issue described by `<issue>`, `<issue-id>` and `<issue-title>`
    issue: Option<PublicationIssue>,
}

/// A `<pub-date>` of an article
///
/// JATS 1.1+ states the kind of publication event (`date-type`) separately
/// from the format published in (`publication-format`), whereas the legacy
/// `pub-type` conflates them (e.g. `epub`, `ppub`). Each is retained as it was
/// stated so that it can be emitted again in the same style.
struct PubDate {
    /// The `date-type`, or a legacy `pub-type`
    date_type: Option<String>,
    /// The `publication-format`, only for a date without a legacy `pub-type`
    format: Option<String>,
    /// The ISO 8601 date
    date: String,
}

impl PubDate {
    /// Rank a date by how well it represents the date the article was published
    ///
    /// The kind of event is considered first, so that, for example, an
    /// electronic collection date is not preferred over a print publication
    /// date. Within an event, an electronic or unqualified date is preferred
    /// over a print date, which is often only a year or a month.
    fn rank(&self) -> (u8, u8) {
        let (event, format) = match self.date_type.as_deref() {
            Some("epub" | "electronic") => ("pub", Some("electronic")),
            Some("ppub" | "print") => ("pub", Some("print")),
            date_type => (date_type.unwrap_or("pub"), self.format.as_deref()),
        };

        let event = match event {
            "pub" | "publication" => 3,
            "epub-original" | "epreprint" | "preprint" => 2,
            "collection" | "collected" => 1,
            _ => 0,
        };
        let format = u8::from(format != Some("print"));

        (event, format)
    }
}

impl ArticleMetaExtra {
    /// Set the article's dates and add the retained metadata to `Article.extra`
    fn apply(self, article: &mut Article) {
        if let Some(PubDate { date, .. }) = self
            .pub_dates
            .iter()
            .enumerate()
            .max_by_key(|(index, pub_date)| {
                (
                    pub_date.rank(),
                    pub_date.date.matches('-').count(),
                    // `max_by_key` returns the last maximum, so invert the
                    // index to keep the first of equally good dates
                    usize::MAX - index,
                )
            })
            .map(|(.., pub_date)| pub_date)
        {
            article.date_published = Some(DateTime::new(date.clone()));
        }

        // The publication is built from the journal outwards, once all of the
        // article metadata has been seen, so that neither a repeated element
        // nor the order of the elements changes its structure
        let mut is_part_of = article.options.is_part_of.take();
        if let Some(volume) = self.volume {
            is_part_of = Some(CreativeWorkVariant::PublicationVolume(PublicationVolume {
                is_part_of: is_part_of.map(Box::new),
                ..volume
            }));
        }
        if let Some(issue) = self.issue {
            is_part_of = Some(CreativeWorkVariant::PublicationIssue(PublicationIssue {
                is_part_of: is_part_of.map(Box::new),
                ..issue
            }));
        }
        article.options.is_part_of = is_part_of;

        let mut extra = Object::new();

        // A single untyped publication date is fully represented by
        // `datePublished`, so is not repeated here
        if self.pub_dates.len() > 1
            || self
                .pub_dates
                .iter()
                .any(|pub_date| pub_date.date_type.is_some() || pub_date.format.is_some())
        {
            let dates = self
                .pub_dates
                .into_iter()
                .map(
                    |PubDate {
                         date_type,
                         format,
                         date,
                     }| {
                        let mut object = Object::new();
                        for (key, value) in [("type", date_type), ("format", format)] {
                            if let Some(value) = value {
                                object.insert(key.to_string(), Primitive::String(value));
                            }
                        }
                        object.insert("date".to_string(), Primitive::String(date));
                        Primitive::Object(object)
                    },
                )
                .collect();
            extra.insert(
                "publicationDates".to_string(),
                Primitive::Array(Array(dates)),
            );
        }

        // `dateReceived` and `dateAccepted` represent the common cases; the
        // full history is only needed when it has other kinds of event
        if self.history_dates.iter().any(|(date_type, ..)| {
            !matches!(date_type.as_deref(), Some("received") | Some("accepted"))
        }) {
            extra.insert(
                "historyDates".to_string(),
                Primitive::Array(typed_dates(&self.history_dates, "type")),
            );
        }

        if !self.pub_history.is_empty() {
            extra.insert(
                "publicationHistory".to_string(),
                Primitive::Array(Array(
                    self.pub_history
                        .into_iter()
                        .map(Primitive::Object)
                        .collect(),
                )),
            );
        }

        if !self.resources.is_empty() {
            extra.insert(
                "resources".to_string(),
                Primitive::Array(Array(
                    self.resources.into_iter().map(Primitive::Object).collect(),
                )),
            );
        }

        for (name, value) in self.copyright {
            extra.insert(name.to_string(), Primitive::String(value));
        }

        if self.licenses.iter().any(|(.., text)| text.is_some()) {
            let text = match self.licenses.as_slice() {
                // The only license, so there is no doubt what the text is about
                [(_, Some(text))] => Primitive::String(text.clone()),
                licenses => Primitive::Array(Array(
                    licenses
                        .iter()
                        .map(|(url, text)| {
                            let mut license = Object::new();
                            for (name, value) in [("url", url), ("text", text)] {
                                if let Some(value) = value {
                                    license.insert(name.into(), Primitive::String(value.clone()));
                                }
                            }
                            Primitive::Object(license)
                        })
                        .collect(),
                )),
            };
            extra.insert("licenseText".to_string(), text);
        }

        if !self.author_notes.is_empty() {
            extra.insert(
                "authorNotes".to_string(),
                Primitive::Array(Array(
                    self.author_notes
                        .into_iter()
                        .map(Primitive::Object)
                        .collect(),
                )),
            );
        }

        if !extra.is_empty() {
            article
                .options
                .extra
                .get_or_insert_default()
                .extend(extra.0);
        }
    }
}

/// Represent typed dates as objects that can be stored in `Article.extra`
fn typed_dates(dates: &[(Option<String>, String)], type_key: &str) -> Array {
    let dates = dates
        .iter()
        .map(|(date_type, date)| {
            let mut object = Object::new();
            if let Some(date_type) = date_type {
                object.insert(
                    type_key.to_string(),
                    Primitive::String(date_type.to_string()),
                );
            }
            object.insert("date".to_string(), Primitive::String(date.to_string()));
            Primitive::Object(object)
        })
        .collect::<Vec<Primitive>>();

    Array(dates)
}

/// Decode an `<article-meta>` (or a sub-article's `<front-stub>`) tag to
/// properties on an [`Article`]
pub(super) fn decode_article_meta(
    path: &str,
    node: &Node,
    article: &mut Article,
    losses: &mut DecodeContext,
) {
    let correspondence_emails = correspondence_emails(node);
    let affiliations = affiliations(node);
    let mut extra = ArticleMetaExtra::default();

    for child in node.children() {
        let tag = child.tag_name().name();
        let child_path = extend_path(path, tag);
        match tag {
            "abstract" | "trans-abstract" => decode_abstract(&child_path, &child, article, losses),
            "article-categories" => decode_article_categories(&child_path, &child, article, losses),
            "article-id" => decode_article_id(&child_path, &child, article, losses),
            "article-version" => decode_article_version(&child_path, &child, article, losses),
            "pub-date" => decode_pub_date(&child_path, &child, &mut extra, losses),
            "history" => decode_history(&child_path, &child, article, &mut extra, losses),
            "pub-history" => decode_pub_history(&child_path, &child, &mut extra, losses),
            "volume" => decode_volume(&child_path, &child, &mut extra, losses),
            "issue" => decode_issue(&child_path, &child, &mut extra, losses),
            "issue-id" => decode_issue_id(&child_path, &child, &mut extra, losses),
            "issue-title" => decode_issue_title(&child_path, &child, &mut extra, losses),
            "fpage" => decode_fpage(&child_path, &child, article, losses),
            "lpage" => decode_lpage(&child_path, &child, article, losses),
            "page-range" => decode_page_range(&child_path, &child, article, losses),
            "elocation-id" => decode_elocation_id(&child_path, &child, article, losses),
            "permissions" => decode_permissions(&child_path, &child, article, &mut extra, losses),
            "self-uri" => decode_self_uri(&child_path, &child, &mut extra, losses),
            "counts" => decode_counts(&child_path, &child, losses),
            "custom-meta-group" | "custom-meta-wrap" => {
                decode_custom_meta_group(&child_path, &child, losses)
            }
            "funding-group" => decode_funding_group(&child_path, &child, article, losses),
            "contrib-group" => decode_contrib_group(
                &child_path,
                &child,
                &correspondence_emails,
                &affiliations,
                article,
                losses,
            ),
            // An affiliation is decoded onto each contributor that refers to it,
            // so only one that nothing refers to is lost
            "aff" => {
                if !affiliations.is_referenced(child.attribute("id").unwrap_or_default()) {
                    record_node_lost(path, &child, losses)
                }
            }
            "author-notes" => decode_author_notes(&child_path, &child, &mut extra, losses),
            "title-group" => decode_title_group(&child_path, &child, article, losses),
            "kwd-group" => decode_kwd_group(&child_path, &child, article, losses),
            _ => record_node_lost(path, &child, losses),
        };
    }

    extra.apply(article);
}

/// Collect correspondence email addresses by the id referenced from contributors.
fn correspondence_emails(node: &Node) -> BTreeMap<String, Vec<String>> {
    node.children()
        .find(|child| child.has_tag_name("author-notes"))
        .into_iter()
        .flat_map(|notes| {
            notes
                .children()
                .filter(|child| child.has_tag_name("corresp"))
        })
        .filter_map(|correspondence| {
            let id = correspondence.attribute("id")?.to_string();
            let emails = correspondence
                .descendants()
                .filter(|child| child.has_tag_name("email"))
                .filter_map(|child| child.text().map(str::to_string))
                .collect::<Vec<_>>();
            (!emails.is_empty()).then_some((id, emails))
        })
        .collect()
}

/// Every `<aff>` of an article, and the ids that its contributors refer to
///
/// JATS allows an affiliation to be nested in the contributor it belongs to, to
/// be a sibling of the contributors in their `<contrib-group>`, or to stand on
/// its own in the article metadata, in each case addressed by id. Collecting
/// them all before any contributor is decoded means that a contributor resolves
/// its affiliations the same way wherever they are written, and that an
/// affiliation consumed in that way is not also reported as lost.
#[derive(Default)]
struct Affiliations {
    /// Each `<aff>` that has an id, by that id
    by_id: BTreeMap<String, Organization>,
    /// The ids that `<xref ref-type="aff">` elements refer to
    referenced: BTreeSet<String>,
}

impl Affiliations {
    /// Get the affiliation with an id
    fn get(&self, id: &str) -> Option<&Organization> {
        self.by_id.get(id)
    }

    /// Whether any contributor refers to the affiliation with an id
    fn is_referenced(&self, id: &str) -> bool {
        self.referenced.contains(id)
    }
}

/// Collect the affiliations of an `<article-meta>` (or `<front-stub>`)
fn affiliations(node: &Node) -> Affiliations {
    let mut affiliations = Affiliations::default();

    for descendant in node.descendants().filter(Node::is_element) {
        match descendant.tag_name().name() {
            "aff" => {
                if let Some(id) = descendant.attribute("id") {
                    affiliations
                        .by_id
                        .insert(id.to_string(), decode_aff(&descendant));
                }
            }
            "xref" if matches!(descendant.attribute("ref-type"), Some("aff")) => {
                if let Some(id) = descendant.attribute("rid") {
                    affiliations.referenced.extend(
                        id.split_whitespace()
                            .map(String::from)
                            .collect::<Vec<String>>(),
                    );
                }
            }
            _ => {}
        }
    }

    affiliations
}

/// Decode an `<author-notes>` element
///
/// Author notes are about the contributors rather than about the content of the
/// article. Retain their id, type, label and text in `Article.extra`. The
/// contributor also receives any linked email addresses, but these alone do
/// not capture the postal address or instructions in a correspondence note.
fn decode_author_notes(
    path: &str,
    node: &Node,
    extra: &mut ArticleMetaExtra,
    losses: &mut DecodeContext,
) {
    record_attrs_lost(path, node, [], losses);

    for child in node.children().filter(Node::is_element) {
        let tag = child.tag_name().name();
        match tag {
            "fn" | "corresp" => {
                let mut object = Object::new();
                if tag == "corresp" {
                    object.insert("element".into(), Primitive::String(tag.into()));
                }
                for (name, value) in [
                    ("id", child.attribute("id")),
                    ("type", child.attribute("fn-type")),
                    (
                        "label",
                        child
                            .children()
                            .find(|grandchild| grandchild.has_tag_name("label"))
                            .and_then(|label| label.text())
                            .map(str::trim),
                    ),
                ] {
                    if let Some(value) = value.filter(|value| !value.is_empty()) {
                        object.insert(name.to_string(), Primitive::String(value.to_string()));
                    }
                }

                // Keep punctuation next to inline text, including after an
                // email address. Only block boundaries need inserted spaces.
                let text = child
                    .children()
                    .filter(|grandchild| !grandchild.has_tag_name("label"))
                    .flat_map(|part| part.descendants())
                    .filter_map(|part| match part.tag_name().name() {
                        "break" | "p" | "list-item" => Some(" "),
                        _ if part.is_text() => part.text(),
                        _ => None,
                    })
                    .collect::<String>();
                let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
                if text.is_empty() {
                    continue;
                }
                object.insert("text".to_string(), Primitive::String(text));

                extra.author_notes.push(object);
            }
            _ => record_node_lost(path, &child, losses),
        }
    }
}

/// Decode an `<abstract>` or `<trans-abstract>` element
///
/// Articles may have more than one abstract, typically an untyped one plus a
/// graphical, plain language or translated abstract. The untyped abstract is the
/// article's `abstract`; the others are kept in `parts` as nested works that
/// carry only an `abstract`, along with their `abstract-type` as a genre.
/// Translations also carry their language as `inLanguage` metadata, as in the
/// TEI decoder.
fn decode_abstract(path: &str, node: &Node, article: &mut Article, losses: &mut DecodeContext) {
    let abstract_type = node.attribute("abstract-type").map(String::from);
    let is_translation = node.has_tag_name("trans-abstract");
    let is_primary = !is_translation && abstract_type.is_none() && article.r#abstract.is_none();
    // A translation carries its own language; an ordinary abstract does not
    // become a translation just because it inherits the article's language.
    for attr in node.attributes() {
        let is_xml_lang = attr.namespace() == Some(NS_XML_URI) && attr.name() == "lang";
        let is_handled =
            matches!(attr.name(), "abstract-type" | "id") || (is_translation && is_xml_lang);
        if !is_handled {
            losses.add(format!("{path}/@{}", attr.name()));
        }
    }

    // Use depth = 1 so that headings within abstract are at least level 2
    let content: Vec<Block> = decode_blocks(path, node.children(), losses, 1)
        .into_iter()
        .filter(|block| match block {
            Block::Heading(Heading { content, .. }) => {
                to_text(content).to_lowercase() != "abstract"
            }
            _ => true,
        })
        .collect();

    if is_primary {
        if let Some(id) = node.attribute("id") {
            article
                .options
                .extra
                .get_or_insert_default()
                .insert("abstractId".to_string(), Primitive::String(id.to_string()));
        }
        article.r#abstract = Some(content);
        return;
    }

    let language = node
        .ancestors()
        .find_map(|ancestor| ancestor.attribute((NS_XML_URI, "lang")))
        .filter(|language| !language.is_empty());
    let extra = is_translation.then(|| match language {
        Some(language) => Object::from([(
            "inLanguage",
            Primitive::String(language.to_ascii_lowercase()),
        )]),
        // Otherwise nothing would distinguish it from an ordinary abstract
        None => Object::from([("isTranslation", Primitive::Boolean(true))]),
    });

    let part = CreativeWorkVariant::Article(Article {
        id: node.attribute("id").map(String::from),
        r#abstract: Some(content),
        options: Box::new(ArticleOptions {
            genre: abstract_type.map(|abstract_type| vec![abstract_type]),
            extra,
            ..Default::default()
        }),
        ..Default::default()
    });

    article.options.parts.get_or_insert_default().push(part);
}

/// Decode an `<article-categories>` element
fn decode_article_categories(
    path: &str,
    node: &Node,
    article: &mut Article,
    losses: &mut DecodeContext,
) {
    record_attrs_lost(path, node, [], losses);

    for child in node.children() {
        let tag = child.tag_name().name();
        let child_path = extend_path(path, tag);
        match tag {
            "subj-group" => decode_subj_group(&child_path, &child, article, losses),
            _ => record_node_lost(path, &child, losses),
        };
    }
}

/// Decode a `<subj-group>` element by adding its subjects to the article's
/// `about` property
///
/// Subject taxonomies are frequently hierarchical, with each level narrowing
/// the one above it. Each path through the hierarchy becomes one
/// [`PropertyValue`], whose value is the whole path rather than only the
/// broadest or narrowest subject in it.
fn decode_subj_group(path: &str, node: &Node, article: &mut Article, losses: &mut DecodeContext) {
    let subject_type = node.attribute("subj-group-type").map(String::from);

    record_attrs_lost(path, node, ["subj-group-type"], losses);

    let mut subjects = Vec::new();
    collect_subjects(path, node, &[], &mut subjects, losses);

    let about = article.options.about.get_or_insert_default();
    for mut subject in subjects {
        let value = if subject.len() == 1 {
            Primitive::String(subject.swap_remove(0))
        } else {
            Primitive::Array(Array(subject.into_iter().map(Primitive::String).collect()))
        };

        about.push(ThingVariant::PropertyValue(PropertyValue {
            property_id: subject_type.clone(),
            value,
            ..Default::default()
        }));
    }
}

/// Collect each path from the outermost to an innermost `<subject>` of a
/// `<subj-group>`
fn collect_subjects(
    path: &str,
    node: &Node,
    prefix: &[String],
    subjects: &mut Vec<Vec<String>>,
    losses: &mut DecodeContext,
) {
    let mut here = Vec::new();
    let mut groups = Vec::new();

    for child in node.children() {
        let tag = child.tag_name().name();
        let child_path = extend_path(path, tag);
        match tag {
            "subject" => {
                record_attrs_lost(&child_path, &child, [], losses);
                if let Some(subject) = non_empty_text_deep(&child) {
                    here.push(subject);
                }
            }
            "subj-group" => {
                record_attrs_lost(&child_path, &child, [], losses);
                groups.push((child_path, child));
            }
            _ => record_node_lost(path, &child, losses),
        };
    }

    if groups.is_empty() {
        for subject in here {
            let mut subject_path = prefix.to_vec();
            subject_path.push(subject);
            subjects.push(subject_path);
        }
        return;
    }

    let mut prefix = prefix.to_vec();
    prefix.extend(here);
    for (child_path, group) in groups {
        collect_subjects(&child_path, &group, &prefix, subjects, losses);
    }
}

/// Decode an `<article-id>` element
///
/// A publisher may emit several identifiers of the same type, distinguished
/// only by a qualifier such as `specific-use` or a source-system subtype. The
/// qualifier is kept as the identifier's name so that they remain distinct.
fn decode_article_id(path: &str, node: &Node, article: &mut Article, losses: &mut DecodeContext) {
    let property_id = node.attribute("pub-id-type").map(String::from);
    let name = node
        .attribute("specific-use")
        .or_else(|| node.attribute("sub-type"))
        .map(String::from);

    record_attrs_lost(
        path,
        node,
        ["pub-id-type", "specific-use", "sub-type"],
        losses,
    );

    let Some(id) = non_empty_text(node) else {
        return;
    };

    if property_id
        .as_ref()
        .map(|pid| pid.to_lowercase())
        .as_deref()
        == Some("doi")
        && article.doi.is_none()
    {
        article.doi = Some(strip_doi_prefix(&id));
        return;
    }

    push_identifier(&mut article.options.identifiers, property_id, name, &id);
}

/// Decode an `<elocation-id>` element
///
/// An electronic location identifier stands in for a page range but is an
/// identifier, not a page, so is kept as one rather than as `pageStart`.
fn decode_elocation_id(path: &str, node: &Node, article: &mut Article, losses: &mut DecodeContext) {
    record_attrs_lost(path, node, [], losses);

    let Some(value) = non_empty_text(node) else {
        return;
    };

    push_identifier(
        &mut article.options.identifiers,
        Some("elocation-id".to_string()),
        None,
        &value,
    );
}

/// Decode a `<title-group>` element
///
/// Only the `<article-title>` has a property to go to. A `<subtitle>`, and
/// alternative and translated titles, are recorded as lost.
fn decode_title_group(path: &str, node: &Node, article: &mut Article, losses: &mut DecodeContext) {
    record_attrs_lost(path, node, [], losses);

    for child in node.children() {
        let tag = child.tag_name().name();
        if tag == "article-title" && article.title.is_none() {
            let child_path = extend_path(path, tag);
            record_attrs_lost(&child_path, &child, ["id"], losses);
            article.title = Some(decode_inlines(&child_path, child.children(), losses));
        } else if child.has_tag_name("fn-group")
            && child.attribute("content-type") == Some("pub-status")
            && let Some(status) = non_empty_text_deep(&child)
        {
            // F1000 puts the version and peer review status next to the title.
            article
                .options
                .extra
                .get_or_insert_default()
                .insert("publicationStatus".into(), Primitive::String(status));
        } else {
            record_node_lost(path, &child, losses);
        }
    }
}

/// Decode an `<article-version>` element
fn decode_article_version(
    path: &str,
    node: &Node,
    article: &mut Article,
    losses: &mut DecodeContext,
) {
    record_attrs_lost(path, node, [], losses);

    if let Some(version) = non_empty_text_deep(node) {
        article.options.version = Some(StringOrNumber::String(version))
    };
}

/// Decode a `<pub-date>` element
///
/// An article commonly has several publication dates. They are all retained so
/// that the most specific one can be chosen once they have all been seen,
/// rather than the last one overwriting the others.
fn decode_pub_date(
    path: &str,
    node: &Node,
    extra: &mut ArticleMetaExtra,
    losses: &mut DecodeContext,
) {
    let (date_type, format) = match node.attribute("pub-type") {
        Some(pub_type) => (Some(pub_type), None),
        None => (
            node.attribute("date-type"),
            node.attribute("publication-format"),
        ),
    };

    record_attrs_lost(
        path,
        node,
        [
            "pub-type",
            "date-type",
            "publication-format",
            "iso-8601-date",
        ],
        losses,
    );

    if let Some(date) = date_element_to_date(node) {
        extra.pub_dates.push(PubDate {
            date_type: date_type.map(String::from),
            format: format.map(String::from),
            date,
        });
    }
}

/// Decode a `<history>` element
fn decode_history(
    path: &str,
    node: &Node,
    article: &mut Article,
    extra: &mut ArticleMetaExtra,
    losses: &mut DecodeContext,
) {
    record_attrs_lost(path, node, [], losses);

    for child in node.children() {
        let tag = child.tag_name().name();
        let child_path = extend_path(path, tag);
        match tag {
            "date" => decode_date(&child_path, &child, article, extra, losses),
            _ => record_node_lost(path, &child, losses),
        };
    }
}

/// Decode a `<date>` element
fn decode_date(
    path: &str,
    node: &Node,
    article: &mut Article,
    extra: &mut ArticleMetaExtra,
    losses: &mut DecodeContext,
) {
    let date_type = node.attribute("date-type").map(String::from);

    record_attrs_lost(path, node, ["date-type", "iso-8601-date"], losses);

    let Some(date) = date_element_to_date(node) else {
        return;
    };

    match date_type.as_deref() {
        Some("accepted") => article.options.date_accepted = Some(DateTime::new(date.clone())),
        Some("received") => article.options.date_received = Some(DateTime::new(date.clone())),
        _ => {}
    }

    extra.history_dates.push((date_type, date));
}

/// Decode a `<pub-history>` element
///
/// Publication history events, such as the posting of a preprint or of a
/// reviewed preprint, are a different kind of milestone from the received and
/// accepted dates of a `<history>`, so are kept apart from them.
fn decode_pub_history(
    path: &str,
    node: &Node,
    extra: &mut ArticleMetaExtra,
    losses: &mut DecodeContext,
) {
    record_attrs_lost(path, node, [], losses);

    for child in node.children() {
        let tag = child.tag_name().name();
        let child_path = extend_path(path, tag);
        if tag != "event" {
            record_node_lost(path, &child, losses);
            continue;
        }

        let event_type = child.attribute("event-type").map(String::from);
        record_attrs_lost(&child_path, &child, ["event-type"], losses);

        let mut date_type = None;
        let mut date = None;
        let mut description = None;
        let mut url = None;
        for grandchild in child.children() {
            let tag = grandchild.tag_name().name();
            let grandchild_path = extend_path(&child_path, tag);
            match tag {
                "date" => {
                    date_type = grandchild.attribute("date-type").map(String::from);
                    record_attrs_lost(
                        &grandchild_path,
                        &grandchild,
                        ["date-type", "iso-8601-date"],
                        losses,
                    );
                    date = date_element_to_date(&grandchild);
                }
                "event-desc" => {
                    record_attrs_lost(&grandchild_path, &grandchild, [], losses);
                    description = non_empty_text_deep(&grandchild);
                }
                "self-uri" => {
                    record_attrs_lost(&grandchild_path, &grandchild, ["href"], losses);
                    url = grandchild.attribute((XLINK, "href")).map(String::from);
                }
                _ => record_node_lost(&child_path, &grandchild, losses),
            };
        }

        let Some(date) = date else {
            record_node_lost(path, &child, losses);
            continue;
        };

        let mut event = Object::new();
        for (key, value) in [
            ("eventType", event_type),
            ("dateType", date_type),
            ("description", description),
        ] {
            if let Some(value) = value {
                event.insert(key.to_string(), Primitive::String(value));
            }
        }
        event.insert("date".to_string(), Primitive::String(date));
        if let Some(url) = url {
            event.insert("url".to_string(), Primitive::String(url));
        }

        extra.pub_history.push(event);
    }
}

/// Decode a `<pub-date>` or `<date>` element to an ISO 8601 date
///
/// Prefers an `iso-8601-date` attribute, if valid, over the date parts because
/// the parts are frequently not zero padded, and sometimes absent.
fn date_element_to_date(node: &Node) -> Option<String> {
    if let Some(date) = node.attribute("iso-8601-date")
        && is_iso_date(date)
    {
        return Some(date.to_string());
    }

    let mut day = None;
    let mut month = None;
    let mut year = None;

    for child in node.children() {
        if let Some(value) = child.text().map(str::trim) {
            match child.tag_name().name() {
                "day" => day = Some(value),
                "month" => month = Some(value),
                "year" => year = Some(value),
                _ => {}
            }
        }
    }

    let year = year?;
    if year.len() != 4 || !year.chars().all(|char| char.is_ascii_digit()) {
        return None;
    }

    let mut date = year.to_string();

    let Some(month) = month.and_then(pad_date_part) else {
        return Some(date);
    };
    date.push('-');
    date.push_str(&month);

    if let Some(day) = day.and_then(pad_date_part) {
        date.push('-');
        date.push_str(&day);
    }

    Some(date)
}

/// Zero pad a month or day so that the emitted date is a valid ISO 8601 date
fn pad_date_part(part: &str) -> Option<String> {
    let part = part.trim_start_matches('0');
    let number: u32 = part.parse().ok()?;
    (number > 0).then(|| format!("{number:02}"))
}

/// Whether a string is an ISO 8601 date, to at least year precision
fn is_iso_date(date: &str) -> bool {
    let mut parts = date.split('-');
    let Some(year) = parts.next() else {
        return false;
    };
    if year.len() != 4 || !year.chars().all(|char| char.is_ascii_digit()) {
        return false;
    }
    parts.all(|part| part.len() == 2 && part.chars().all(|char| char.is_ascii_digit()))
}

/// Decode a `<volume>` element
///
/// JATS allows more than one volume, e.g. a print and an online volume number.
/// The first is the volume the article is part of, and any others are lost.
fn decode_volume(
    path: &str,
    node: &Node,
    extra: &mut ArticleMetaExtra,
    losses: &mut DecodeContext,
) {
    let Some(volume_number) = non_empty_text_deep(node) else {
        record_attrs_lost(path, node, [], losses);
        return;
    };

    if extra.volume.is_some() {
        losses.add(path);
        return;
    }

    record_attrs_lost(path, node, [], losses);

    extra.volume = Some(PublicationVolume {
        volume_number: Some(integer_or_string(&volume_number)),
        ..Default::default()
    });
}

/// Decode an `<issue>` element
fn decode_issue(path: &str, node: &Node, extra: &mut ArticleMetaExtra, losses: &mut DecodeContext) {
    let Some(issue_number) = non_empty_text_deep(node) else {
        record_attrs_lost(path, node, [], losses);
        return;
    };

    let issue = extra.issue.get_or_insert_default();
    if issue.issue_number.is_some() {
        losses.add(path);
        return;
    }

    record_attrs_lost(path, node, [], losses);

    issue.issue_number = Some(integer_or_string(&issue_number));
}

/// Decode an `<fpage>` element
fn decode_fpage(path: &str, node: &Node, article: &mut Article, losses: &mut DecodeContext) {
    record_attrs_lost(path, node, [], losses);

    article.options.page_start = non_empty_text_deep(node).map(|page| integer_or_string(&page))
}

/// Decode an `<lpage>` element
fn decode_lpage(path: &str, node: &Node, article: &mut Article, losses: &mut DecodeContext) {
    record_attrs_lost(path, node, [], losses);

    article.options.page_end = non_empty_text_deep(node).map(|page| integer_or_string(&page))
}

/// Decode a `<page-range>` element
fn decode_page_range(path: &str, node: &Node, article: &mut Article, losses: &mut DecodeContext) {
    record_attrs_lost(path, node, [], losses);

    article.options.pagination = non_empty_text(node)
}

/// Decode an `<issue-id>` element
fn decode_issue_id(
    path: &str,
    node: &Node,
    extra: &mut ArticleMetaExtra,
    losses: &mut DecodeContext,
) {
    let property_id = node.attribute("pub-id-type").map(String::from);

    record_attrs_lost(path, node, ["pub-id-type"], losses);

    let Some(value) = non_empty_text(node) else {
        return;
    };

    let issue = extra.issue.get_or_insert_default();
    if property_id.as_deref().map(str::to_lowercase).as_deref() == Some("doi") {
        issue.doi = Some(strip_doi_prefix(&value));
    } else {
        push_identifier(&mut issue.options.identifiers, property_id, None, &value);
    }
}

/// Decode an `<issue-title>` element
fn decode_issue_title(
    path: &str,
    node: &Node,
    extra: &mut ArticleMetaExtra,
    losses: &mut DecodeContext,
) {
    record_attrs_lost(path, node, [], losses);

    let title = decode_inlines(path, node.children(), losses);
    if title.is_empty() {
        return;
    }

    extra.issue.get_or_insert_default().options.title = Some(title);
}

/// Decode a `<permissions>` element
///
/// The license URL is the machine readable part and goes in `Article.licenses`.
/// Copyright details and any license prose are retained as structured metadata
/// because the schema has no properties for them.
fn decode_permissions(
    path: &str,
    node: &Node,
    article: &mut Article,
    extra: &mut ArticleMetaExtra,
    losses: &mut DecodeContext,
) {
    record_attrs_lost(path, node, [], losses);

    for child in node.children() {
        let tag = child.tag_name().name();
        let child_path = extend_path(path, tag);
        match tag {
            "copyright-statement" | "copyright-year" | "copyright-holder" => {
                record_attrs_lost(&child_path, &child, ["content-type"], losses);
                if let Some(value) = non_empty_text_deep(&child) {
                    let name = match tag {
                        "copyright-statement" => "copyrightStatement",
                        "copyright-year" => "copyrightYear",
                        _ => "copyrightHolder",
                    };
                    // Some publishers repeat these for the issue as well as the
                    // article; the first, which is the article's, is kept
                    if !extra.copyright.iter().any(|(key, ..)| key == &name) {
                        extra.copyright.push((name, value));
                    }
                }
            }
            "license" => decode_license(&child_path, &child, article, extra, losses),
            // Marks the article as free to read, which the license URL conveys
            "free_to_read" => record_attrs_lost(&child_path, &child, [], losses),
            _ => record_node_lost(path, &child, losses),
        };
    }
}

/// Decode a `<license>` element
fn decode_license(
    path: &str,
    node: &Node,
    article: &mut Article,
    extra: &mut ArticleMetaExtra,
    losses: &mut DecodeContext,
) {
    record_attrs_lost(path, node, ["href", "license-type"], losses);

    let mut url = node.attribute((XLINK, "href")).map(String::from);
    let mut text = String::new();

    for child in node.children() {
        let tag = child.tag_name().name();
        let child_path = extend_path(path, tag);
        match tag {
            "license_ref" => {
                record_attrs_lost(
                    &child_path,
                    &child,
                    ["specific-use", "content-type"],
                    losses,
                );
                if url.is_none() {
                    url = non_empty_text(&child);
                }
            }
            "license-p" | "p" => {
                record_attrs_lost(&child_path, &child, [], losses);
                if url.is_none() {
                    url = child
                        .descendants()
                        .find(|descendant| descendant.has_tag_name("ext-link"))
                        .and_then(|link| link.attribute((XLINK, "href")))
                        .map(String::from);
                }
                // Only the prose is kept, because the license statement is
                // metadata rather than article content
                if let Some(paragraph) = non_empty_text_deep(&child) {
                    if !text.is_empty() {
                        text.push_str("\n\n");
                    }
                    text.push_str(&paragraph);
                }
            }
            _ => record_node_lost(path, &child, losses),
        };
    }

    let license = (url.clone(), (!text.is_empty()).then_some(text));
    if license != (None, None) && !extra.licenses.contains(&license) {
        extra.licenses.push(license);
    }

    if let Some(url) = url {
        let licenses = article.options.licenses.get_or_insert_default();
        let license = CreativeWorkVariantOrString::String(url);
        if !licenses.contains(&license) {
            licenses.push(license);
        }
    }
}

/// Decode a `<self-uri>` element
///
/// Links to the article's own PDF, source and other representations are useful,
/// but publishing systems also emit absolute paths within their own file
/// systems. Those are not portable so are filtered out, with a loss.
fn decode_self_uri(
    path: &str,
    node: &Node,
    extra: &mut ArticleMetaExtra,
    losses: &mut DecodeContext,
) {
    let content_type = node.attribute("content-type").map(String::from);
    let role = node.attribute((XLINK, "role")).map(String::from);
    let href = node.attribute((XLINK, "href")).map(str::trim);

    record_attrs_lost(path, node, ["content-type", "href", "role"], losses);

    let Some(href) = href.filter(|href| !href.is_empty()) else {
        losses.add(path);
        return;
    };

    if href.starts_with("file:/") || href.starts_with('/') {
        losses.add(extend_path(path, "@href"));
        return;
    }

    let mut resource = Object::new();
    if let Some(content_type) = content_type {
        resource.insert("type".to_string(), Primitive::String(content_type));
    }
    if let Some(role) = role {
        resource.insert("role".to_string(), Primitive::String(role));
    }
    resource.insert("url".to_string(), Primitive::String(href.to_string()));

    if !extra.resources.contains(&resource) {
        extra.resources.push(resource);
    }
}

/// Decode a `<counts>` element
///
/// Figure, table, page and word counts are all derivable from, or specific to,
/// the publisher's own rendering of the article. Each is reported as a distinct
/// loss rather than dropping the group as a whole.
fn decode_counts(path: &str, node: &Node, losses: &mut DecodeContext) {
    record_attrs_lost(path, node, [], losses);

    for child in node.children() {
        record_node_lost(path, &child, losses);
    }
}

/// Decode a `<custom-meta-group>` element
///
/// Custom metadata is by definition outside the JATS vocabulary, and in the
/// examples seen is source-system state. Each entry is reported by name so that
/// the loss says which metadata was dropped.
fn decode_custom_meta_group(path: &str, node: &Node, losses: &mut DecodeContext) {
    record_attrs_lost(path, node, [], losses);

    for child in node.children() {
        if !child.has_tag_name("custom-meta") {
            record_node_lost(path, &child, losses);
            continue;
        }

        let name = child
            .children()
            .find(|grandchild| grandchild.has_tag_name("meta-name"))
            .and_then(|grandchild| non_empty_text(&grandchild));

        match name {
            Some(name) => losses.add(format!("{path}/custom-meta[meta-name='{name}']")),
            None => losses.add(extend_path(path, "custom-meta")),
        }
    }
}

/// Decode a `<funding-group>` element
///
/// Every organization that funded the article becomes one of its `funders`, and
/// each `<award-group>` also becomes a grant in `fundedBy` so that an award
/// keeps its identifier, its funding source and its recipients. A recipient is
/// held as a `fundedItem` of the grant, which is what the schema has for the
/// thing that a grant supports. Each `<funding-statement>` that has text becomes
/// a funding section of the article's content: the schema has no property for
/// the statement, so it is normalized into a [`SectionType::Funding`] section,
/// which is encoded in the body rather than in a `<funding-group>`.
fn decode_funding_group(
    path: &str,
    node: &Node,
    article: &mut Article,
    losses: &mut DecodeContext,
) {
    record_attrs_lost(path, node, [], losses);

    let mut funders: Vec<PersonOrOrganization> = Vec::new();
    let mut grants = Vec::new();
    for child in node.children().filter(Node::is_element) {
        let tag = child.tag_name().name();
        let child_path = extend_path(path, tag);
        if tag == "funding-statement" {
            record_attrs_lost(&child_path, &child, ["id"], losses);
            let content = decode_inlines(&child_path, child.children(), losses);
            if to_text(&content).trim().is_empty() {
                // An empty statement is not kept, but an id on it is lost
                if child.has_attribute("id") {
                    record_node_lost(path, &child, losses);
                }
                continue;
            }
            article.content.push(Block::Section(Section {
                id: child.attribute("id").map(String::from),
                section_type: Some(SectionType::Funding),
                content: vec![p(content)],
                ..Default::default()
            }));
            continue;
        }
        if tag != "award-group" {
            record_node_lost(path, &child, losses);
            continue;
        }

        record_attrs_lost(&child_path, &child, ["id"], losses);

        let mut grant = MonetaryGrant {
            id: child.attribute("id").map(String::from),
            ..Default::default()
        };
        for grandchild in child.children().filter(Node::is_element) {
            let tag = grandchild.tag_name().name();
            match tag {
                "funding-source" => {
                    if let Some(funder) =
                        decode_funding_source(&extend_path(&child_path, tag), &grandchild, losses)
                    {
                        if !funders.contains(&funder) {
                            funders.push(funder.clone());
                        }
                        grant.options.funders.get_or_insert_default().push(funder);
                    }
                }
                "award-id" => {
                    if let Some(value) = non_empty_text_deep(&grandchild) {
                        push_identifier(
                            &mut grant.options.identifiers,
                            Some("award-id".to_string()),
                            None,
                            &value,
                        );
                    }
                }
                "principal-award-recipient" | "principal-investigator" => {
                    let recipients = decode_award_recipients(
                        &extend_path(&child_path, tag),
                        &grandchild,
                        losses,
                    );
                    if !recipients.is_empty() {
                        grant
                            .options
                            .funded_items
                            .get_or_insert_default()
                            .extend(recipients);
                    }
                }
                "award-desc" => {
                    grant.options.description = non_empty_text_deep(&grandchild);
                }
                _ => record_node_lost(&child_path, &grandchild, losses),
            }
        }

        if grant.options.identifiers.is_some()
            || grant.options.funded_items.is_some()
            || grant.options.description.is_some()
        {
            grants.push(grant);
        }
    }

    // An article may have more than one `<funding-group>`, each of which adds
    // to its funding rather than replacing it
    let existing = article.options.funders.get_or_insert_default();
    for funder in funders {
        if !existing.contains(&funder) {
            existing.push(funder);
        }
    }
    if existing.is_empty() {
        article.options.funders = None;
    }

    if !grants.is_empty() {
        article
            .options
            .funded_by
            .get_or_insert_default()
            .extend(grants.into_iter().map(GrantOrMonetaryGrant::MonetaryGrant));
    }
}

/// Decode the people and organizations of a `<principal-award-recipient>` or
/// `<principal-investigator>`
///
/// A recipient that is not named by a name or an institution (e.g. one written
/// as running text, or a `<contrib>`) is recorded as lost.
fn decode_award_recipients(
    path: &str,
    node: &Node,
    losses: &mut DecodeContext,
) -> Vec<ThingVariant> {
    record_attrs_lost(path, node, [], losses);

    let mut recipients = Vec::new();
    for child in node.children() {
        let tag = child.tag_name().name();
        let child_path = extend_path(path, tag);
        if is_name_element(tag) {
            if let Some(person) = decode_person_name(&child_path, &child, losses) {
                recipients.push(ThingVariant::Person(person));
            }
        } else if tag == "institution"
            && let Some(name) = non_empty_text_deep(&child)
        {
            record_attrs_lost(&child_path, &child, [], losses);
            recipients.push(ThingVariant::Organization(Organization {
                name: Some(name),
                ..Default::default()
            }));
        } else {
            record_node_lost(path, &child, losses);
        }
    }
    recipients
}

/// Decode a `<funding-source>` element
fn decode_funding_source(
    path: &str,
    node: &Node,
    losses: &mut DecodeContext,
) -> Option<PersonOrOrganization> {
    // A link is often to the funder's entry in a registry, but not always, so
    // it is kept as the funder's URL rather than as an identifier of some kind
    let url = node
        .attribute((XLINK, "href"))
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .map(String::from);

    record_attrs_lost(path, node, ["href"], losses);

    let mut name = None;
    let mut ror = None;
    let mut identifiers = None;

    for child in node.descendants() {
        let tag = child.tag_name().name();
        if tag == "institution" {
            if name.is_none() {
                name = non_empty_text_deep(&child);
            }
        } else if tag == "institution-id"
            && let Some(value) = non_empty_text_deep(&child)
        {
            match child.attribute("institution-id-type") {
                // A funder is most often identified by a Crossref Funder
                // Registry id, which is kept with the kind of id that it is so
                // that it can be emitted again as one
                Some("ror") => ror = Some(strip_ror_prefix(&value)),
                id_type => {
                    push_identifier(&mut identifiers, id_type.map(String::from), None, &value)
                }
            }
        }
    }

    // A funder named as running text, possibly with formatting, rather than
    // as an `<institution>`
    if name.is_none() {
        let text = node
            .descendants()
            .filter(|descendant| {
                descendant.is_text()
                    && !descendant
                        .ancestors()
                        .take_while(|ancestor| ancestor != node)
                        .any(|ancestor| ancestor.has_tag_name("institution-id"))
            })
            .filter_map(|descendant| descendant.text())
            .collect::<String>();
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        name = (!text.is_empty()).then_some(text);
    }

    if name.is_none() && ror.is_none() && identifiers.is_none() && url.is_none() {
        return None;
    }

    Some(PersonOrOrganization::Organization(Organization {
        name,
        ror,
        options: Box::new(OrganizationOptions {
            identifiers,
            url,
            ..Default::default()
        }),
        ..Default::default()
    }))
}

/// The role of a contributor, as far as the schema can represent it
#[derive(Clone, Copy, PartialEq, Eq)]
enum ContribRole {
    Author,
    Editor,
}

impl ContribRole {
    /// Parse a `contrib-type`, or the `content-type` of a `<contrib-group>`
    ///
    /// Allows for variants such as `senior_editor`.
    fn parse(value: &str) -> Option<Self> {
        let value = value.to_lowercase();
        if value.contains("author") {
            Some(Self::Author)
        } else if value.contains("editor") {
            Some(Self::Editor)
        } else {
            None
        }
    }
}

/// Decode a `<contrib-group>` element
///
/// An `<aff>` within the group is decoded onto each contributor that refers to
/// it. JATS4R allows those references to be omitted when a group has a single
/// affiliation that applies to all of its contributors, so such an affiliation
/// is given to each contributor in the group that has none of its own.
fn decode_contrib_group(
    path: &str,
    node: &Node,
    correspondence_emails: &BTreeMap<String, Vec<String>>,
    affiliations: &Affiliations,
    article: &mut Article,
    losses: &mut DecodeContext,
) {
    let handled = node
        .attribute("content-type")
        .is_some_and(|value| {
            value.eq_ignore_ascii_case("author") || value.eq_ignore_ascii_case("editor")
        })
        .then_some("content-type");
    record_attrs_lost(path, node, handled, losses);

    let group_affs = node
        .children()
        .filter(|child| child.has_tag_name("aff"))
        .collect::<Vec<_>>();
    let group_affiliation = match group_affs.as_slice() {
        [aff]
            if !node.descendants().any(|descendant| {
                descendant.has_tag_name("xref") && descendant.attribute("ref-type") == Some("aff")
            }) && !affiliations.is_referenced(aff.attribute("id").unwrap_or_default()) =>
        {
            Some(decode_aff(aff))
        }
        _ => None,
    };

    let mut authors = Vec::new();
    let mut editors = Vec::new();
    for child in node.children().filter(Node::is_element) {
        let tag = child.tag_name().name();
        match tag {
            "aff" => {
                // Decoded onto each contributor that refers to it
                if group_affiliation.is_none()
                    && !affiliations.is_referenced(child.attribute("id").unwrap_or_default())
                {
                    record_node_lost(path, &child, losses);
                }
            }
            "contrib" => {
                // A contributor that is neither an author nor an editor has
                // nowhere to go, so is reported as one loss rather than as each
                // of its parts
                let Some(role) = contrib_role(&child) else {
                    record_node_lost(path, &child, losses);
                    continue;
                };

                let (mut contributor, credit_roles) = decode_contrib(
                    &extend_path(path, tag),
                    &child,
                    role,
                    correspondence_emails,
                    affiliations,
                    losses,
                );

                // A contributor with nothing at all to say about them is not
                // added as an empty placeholder
                if matches!(&contributor, PersonOrOrganization::Person(person) if *person == Person::default())
                {
                    record_node_lost(path, &child, losses);
                    continue;
                }

                if let Some(affiliation) = &group_affiliation
                    && let PersonOrOrganization::Person(person) = &mut contributor
                    && person.affiliations.is_none()
                {
                    person.affiliations = Some(vec![affiliation.clone()]);
                }

                match role {
                    ContribRole::Author if credit_roles.is_empty() => {
                        authors.push(match contributor {
                            PersonOrOrganization::Person(person) => Author::Person(person),
                            PersonOrOrganization::Organization(org) => Author::Organization(org),
                        })
                    }
                    // A contributor with CRediT roles becomes one `AuthorRole`
                    // per role, each sharing the same author
                    ContribRole::Author => {
                        authors.extend(credit_roles.into_iter().map(|role_name| {
                            Author::AuthorRole(match &contributor {
                                PersonOrOrganization::Person(person) => {
                                    AuthorRole::person(person.clone(), role_name)
                                }
                                PersonOrOrganization::Organization(org) => {
                                    AuthorRole::org(org.clone(), role_name)
                                }
                            })
                        }))
                    }
                    ContribRole::Editor => match contributor {
                        PersonOrOrganization::Person(person) => editors.push(person),
                        // `CreativeWork.editors` is a list of people
                        PersonOrOrganization::Organization(..) => {
                            record_node_lost(path, &child, losses)
                        }
                    },
                }
            }
            _ => record_node_lost(path, &child, losses),
        }
    }

    if !authors.is_empty() {
        article.authors.get_or_insert_default().extend(authors);
    }

    if !editors.is_empty() {
        article
            .options
            .editors
            .get_or_insert_default()
            .extend(editors);
    }
}

/// The role declared by a `<contrib>`'s enclosing `<contrib-group>`, if any
///
/// Groups with other, free-form, classifications (e.g. `section`) do not
/// declare a role and so do not override the default authorship.
fn contrib_group_role(node: &Node) -> Option<ContribRole> {
    node.parent()
        .filter(|parent| parent.has_tag_name("contrib-group"))
        .and_then(|parent| parent.attribute("content-type"))
        .and_then(ContribRole::parse)
}

/// Whether a `contrib-type` describes the kind of entity rather than a role
fn is_contrib_entity(contrib_type: &str) -> bool {
    matches!(contrib_type, "person" | "organization")
}

/// The role of a `<contrib>`, falling back to its group's role when omitted or
/// when the type describes an entity (`person` or `organization`). Explicit
/// contributor roles always take precedence over the group, and only groups
/// that declare a role are inherited from.
///
/// Returns `None` for a contributor that is neither an author nor an editor.
fn contrib_role(node: &Node) -> Option<ContribRole> {
    let contrib_type = node.attribute("contrib-type").map(str::to_lowercase);
    if contrib_type.as_deref().is_none_or(is_contrib_entity)
        && let Some(group_role) = contrib_group_role(node)
    {
        return Some(group_role);
    }

    contrib_type.map_or(Some(ContribRole::Author), |contrib_type| {
        ContribRole::parse(&contrib_type)
    })
}

/// Decode a `<contrib>` element
///
/// Returns the contributor and any CRediT contributor roles found in its
/// `<role>` elements. CRediT roles are only collected for authors, because
/// they are represented as `AuthorRole`s which `CreativeWork.editors` (a list
/// of `Person`s) cannot hold; for editors, `<role>` is kept as a job title.
fn decode_contrib(
    path: &str,
    node: &Node,
    role: ContribRole,
    correspondence_emails: &BTreeMap<String, Vec<String>>,
    article_affiliations: &Affiliations,
    losses: &mut DecodeContext,
) -> (PersonOrOrganization, Vec<AuthorRoleName>) {
    // A contributor is either an author or an editor, so a finer distinction
    // such as `senior_editor` is normalized away and reported. Losses are
    // assessed against the contributor's own `contrib-type`: an entity type
    // superseded by its group's role is redundant, and any normalization of
    // that role is reported on the group instead.
    let contrib_type_handled = node
        .attribute("contrib-type")
        .map(str::to_lowercase)
        .is_some_and(|value| {
            matches!(value.as_str(), "author" | "editor")
                || (is_contrib_entity(&value) && contrib_group_role(node).is_some())
        });
    let not_lost = if contrib_type_handled {
        ["contrib-type", "corresp"].as_slice()
    } else {
        ["corresp"].as_slice()
    };
    record_attrs_lost(path, node, not_lost.iter().copied(), losses);

    let mut person: Option<Person> = None;
    let mut collab_name = None;
    let mut members = Vec::new();
    let mut orcid = None;
    let mut identifiers = None;
    let mut emails = Vec::new();
    let mut address = None;
    let mut job_title = None;
    let mut credit_roles = Vec::new();
    let mut affiliations = Vec::new();

    for child in node.children() {
        let tag = child.tag_name().name();
        let child_path = extend_path(path, tag);
        match tag {
            _ if is_name_element(tag) && person.is_none() => {
                person = decode_person_name(&child_path, &child, losses);
            }
            "collab" if collab_name.is_none() && members.is_empty() => {
                let (name, groups) = decode_collab(&child_path, &child, losses);
                collab_name = name;
                for group in groups {
                    members.extend(decode_collab_members(
                        &extend_path(&child_path, "contrib-group"),
                        &group,
                        correspondence_emails,
                        article_affiliations,
                        losses,
                    ));
                }
            }
            "contrib-id" | "uri"
                if child.attribute("contrib-id-type") == Some("orcid")
                    || (tag == "uri" && child.attribute("content-type") == Some("orcid")) =>
            {
                if orcid.is_none() {
                    orcid = decode_orcid(path, &child, losses);
                }
            }
            "contrib-id" => {
                // A contributor identifier of any other kind, e.g. a Scopus id
                push_identifier(
                    &mut identifiers,
                    child.attribute("contrib-id-type").map(String::from),
                    None,
                    &non_empty_text_deep(&child).unwrap_or_default(),
                );
            }
            "role" => {
                let credit_role = (role == ContribRole::Author)
                    .then(|| decode_credit_role(&child))
                    .flatten();
                let handled_attrs = if credit_role.is_some() {
                    handled_credit_role_attrs(&child)
                } else {
                    Default::default()
                };
                record_attrs_lost(&child_path, &child, handled_attrs, losses);

                if let Some(credit_role) = credit_role {
                    credit_roles.push(credit_role);
                } else if job_title.is_none() {
                    job_title = non_empty_text_deep(&child);
                } else {
                    record_node_lost(path, &child, losses);
                }
            }
            "address" => {
                address = non_empty_text_deep(&child).map(PostalAddressOrString::String);
            }
            "object-id" if orcid.is_none() => {
                orcid = child.attribute((XLINK, "href")).and_then(normalize_orcid);
            }
            "email" => emails.extend(non_empty_text_deep(&child)),
            "aff" => affiliations.push(decode_aff(&child)),
            "xref" if child.attribute("ref-type") == Some("aff") => {
                let ids = child.attribute("rid").unwrap_or_default();
                for id in ids.split_whitespace() {
                    match article_affiliations.get(id) {
                        Some(affiliation) => affiliations.push(affiliation.clone()),
                        // An affiliation that the article does not define
                        None => record_node_lost(path, &child, losses),
                    }
                }
            }
            "xref" if child.attribute("ref-type") == Some("corresp") => {
                match child
                    .attribute("rid")
                    .and_then(|id| correspondence_emails.get(id))
                {
                    Some(correspondence) => emails.extend(correspondence.iter().cloned()),
                    None => record_node_lost(path, &child, losses),
                }
            }
            _ => record_node_lost(path, &child, losses),
        }
    }

    let emails = (!emails.is_empty()).then_some(emails);
    let affiliations = (!affiliations.is_empty()).then_some(affiliations);
    let members = (!members.is_empty()).then_some(members);

    // A `<collab>` names a group rather than a person, and is the only kind of
    // contributor that JATS writes without a personal name
    let Some(person) =
        person.or_else(|| (collab_name.is_none() && members.is_none()).then(Person::default))
    else {
        return (
            PersonOrOrganization::Organization(Organization {
                name: collab_name,
                options: Box::new(OrganizationOptions {
                    identifiers,
                    members,
                    contact_points: emails.map(|emails| {
                        emails
                            .into_iter()
                            .map(|email| ContactPoint {
                                emails: Some(vec![email]),
                                ..Default::default()
                            })
                            .collect()
                    }),
                    ..Default::default()
                }),
                ..Default::default()
            }),
            credit_roles,
        );
    };

    // A collaboration named as well as a person can not be both
    if collab_name.is_some() || members.is_some() {
        losses.add(extend_path(path, "collab"));
    }

    (
        PersonOrOrganization::Person(Person {
            orcid,
            affiliations,
            options: Box::new(PersonOptions {
                identifiers,
                emails,
                address,
                job_title,
                ..*person.options
            }),
            ..person
        }),
        credit_roles,
    )
}

/// Decode the members of a `<collab>`, from a `<contrib-group>` within it
fn decode_collab_members(
    path: &str,
    node: &Node,
    correspondence_emails: &BTreeMap<String, Vec<String>>,
    affiliations: &Affiliations,
    losses: &mut DecodeContext,
) -> Vec<PersonOrOrganization> {
    record_attrs_lost(path, node, [], losses);

    let mut members = Vec::new();
    for child in node.children() {
        let tag = child.tag_name().name();
        if tag == "aff" && affiliations.is_referenced(child.attribute("id").unwrap_or_default()) {
            continue;
        }
        if tag != "contrib" {
            record_node_lost(path, &child, losses);
            continue;
        }

        let child_path = extend_path(path, tag);
        let (member, credit_roles) = decode_contrib(
            &child_path,
            &child,
            ContribRole::Author,
            correspondence_emails,
            affiliations,
            losses,
        );
        // Roles are of the authors of the article, not of members of a group
        if !credit_roles.is_empty() {
            losses.add(extend_path(&child_path, "role"));
        }
        members.push(member);
    }
    members
}

/// Decode a `<role>` element as a CRediT contributor role, if it is one
///
/// Handles both of the styles that publishers use: the JATS 1.2+ vocabulary
/// attributes recommended by JATS4R (`vocab="credit"` with `@vocab-term` and
/// `@vocab-term-identifier`), and the earlier style in which `@content-type`
/// holds the role URI. A `<role>` with no vocabulary attributes is also
/// recognized when its text is a CRediT term, compared leniently with respect
/// to case, dash characters, and "&" versus "and".
fn decode_credit_role(node: &Node) -> Option<AuthorRoleName> {
    if let Some(role) = node
        .attribute("vocab-term-identifier")
        .and_then(AuthorRoleName::from_credit_uri)
    {
        return Some(role);
    }

    if let Some(role) = node
        .attribute("content-type")
        .and_then(AuthorRoleName::from_credit_uri)
    {
        return Some(role);
    }

    if let Some(role) = node
        .attribute("vocab-term")
        .and_then(AuthorRoleName::from_credit)
    {
        return Some(role);
    }

    non_empty_text_deep(node)
        .as_deref()
        .and_then(AuthorRoleName::from_credit)
}

/// Get the attributes consumed while decoding a CRediT `<role>`
fn handled_credit_role_attrs(node: &Node) -> Vec<&'static str> {
    let mut handled = Vec::new();

    if node
        .attribute("vocab")
        .is_some_and(|value| value.eq_ignore_ascii_case("credit"))
    {
        handled.push("vocab");
    }
    if node
        .attribute("vocab-identifier")
        .is_some_and(|value| value.to_ascii_lowercase().contains("credit.niso.org"))
    {
        handled.push("vocab-identifier");
    }
    if node
        .attribute("vocab-term-identifier")
        .and_then(AuthorRoleName::from_credit_uri)
        .is_some()
    {
        handled.push("vocab-term-identifier");
    }
    if node.attribute("content-type").is_some_and(|value| {
        AuthorRoleName::from_credit_uri(value).is_some()
            || matches!(
                value
                    .trim()
                    .trim_end_matches('/')
                    .to_ascii_lowercase()
                    .as_str(),
                "http://credit.niso.org"
                    | "https://credit.niso.org"
                    | "http://credit.casrai.org"
                    | "https://credit.casrai.org"
            )
    }) {
        handled.push("content-type");
    }
    if node
        .attribute("vocab-term")
        .and_then(AuthorRoleName::from_credit)
        .is_some()
    {
        handled.push("vocab-term");
    }

    handled
}

/// Decode the ORCID iD of a `<contrib-id>` or `<uri>` element
///
/// The iD is taken from the element's link if that holds one, and otherwise from
/// its text, so that a link labelled "ORCID" is not mistaken for an iD. An empty
/// element is ignored, but text that is not an iD is recorded as lost.
fn decode_orcid(path: &str, node: &Node, losses: &mut DecodeContext) -> Option<String> {
    if let Some(orcid) = node.attribute((XLINK, "href")).and_then(normalize_orcid) {
        return Some(orcid);
    }

    let text = non_empty_text_deep(node)?;
    let orcid = normalize_orcid(&text);
    if orcid.is_none() {
        record_node_lost(path, node, losses);
    }
    orcid
}

/// Normalize an ORCID iD, or an ORCID URL, to the bare iD
///
/// Returns `None` if the value is not an iD, e.g. a "0000-0002-1825-0097",
/// optionally with an `orcid.org` prefix and a trailing slash.
fn normalize_orcid(value: &str) -> Option<String> {
    let value = value.trim().trim_end_matches('/');
    let value = ["https://", "http://"]
        .iter()
        .find_map(|scheme| value.strip_prefix(scheme))
        .unwrap_or(value);
    let value = value.strip_prefix("www.").unwrap_or(value);
    let id = value
        .strip_prefix("orcid.org/")
        .unwrap_or(value)
        .to_ascii_uppercase();

    let is_orcid = id.len() == 19
        && id.bytes().enumerate().all(|(index, byte)| match index {
            4 | 9 | 14 => byte == b'-',
            18 => byte.is_ascii_digit() || byte == b'X',
            _ => byte.is_ascii_digit(),
        });
    is_orcid.then_some(id)
}

/// Decode an `<aff>` element
///
/// Join institutions and divisions into the name, and address parts into the
/// address, as for a TEI affiliation. Read descendant text so that inline
/// formatting does not lose text, but skip footnotes and reference markers.
/// Each address field, including those within an `<addr-line>`, is a separate
/// part of the address, and other text is a part up to the next field.
fn decode_aff(node: &Node) -> Organization {
    let mut parts = AffParts::default();
    parts.decode_children(node);
    parts.flush_text();
    let AffParts {
        ror,
        identifiers,
        name,
        mut address,
        ..
    } = parts;

    let ror = ror.map(|ror| strip_ror_prefix(&ror));

    let name = if name.is_empty() {
        if address.is_empty() {
            None
        } else {
            // Use address as name
            let name = address.join(", ");
            address.clear();
            Some(name)
        }
    } else {
        Some(name.join(", "))
    };

    let address = (!address.is_empty()).then(|| PostalAddressOrString::String(address.join(", ")));

    Organization {
        name,
        ror,
        options: Box::new(OrganizationOptions {
            address,
            identifiers,
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// The parts of an `<aff>` collected while decoding it
#[derive(Default)]
struct AffParts {
    ror: Option<String>,
    identifiers: Option<Vec<PropertyValueOrString>>,
    name: Vec<String>,
    address: Vec<String>,
    /// Text, and inline formatting, not yet added to the address
    text: String,
}

impl AffParts {
    /// Decode the children of an `<aff>` or `<addr-line>`
    fn decode_children(&mut self, parent: &Node) {
        for child in parent.children() {
            if child.is_text() {
                self.text.push_str(child.text().unwrap_or_default());
                continue;
            }
            // Comments and processing instructions do not split text
            if !child.is_element() || is_aff_marker(&child) {
                continue;
            }

            match child.tag_name().name() {
                "institution-id" => self.push_identifier(&child),
                "named-content"
                    if matches!(
                        child.attribute("content-type"),
                        Some("organisation-division")
                    ) =>
                {
                    self.push_name(&child)
                }
                "institution" => self.push_name(&child),
                "institution-wrap" => {
                    for grandchild in child.children() {
                        match grandchild.tag_name().name() {
                            "institution-id" => self.push_identifier(&grandchild),
                            "institution" => self.push_name(&grandchild),
                            _ => {}
                        }
                    }
                }

                "addr-line" => {
                    self.flush_text();
                    self.decode_children(&child);
                    self.flush_text();
                }
                "city" | "state" | "postal-code" | "country" => self.push_address(&child),
                "named-content"
                    if matches!(
                        child.attribute("content-type"),
                        Some("street" | "city" | "country-part" | "county-part" | "country")
                    ) =>
                {
                    self.push_address(&child)
                }

                // A superscript before any other content is a label
                "sup" if self.is_empty() => {}
                "italic" | "bold" | "sup" | "sub" | "sc" | "underline" | "overline"
                | "monospace" | "roman" | "sans-serif" | "styled-content" | "named-content"
                | "abbrev" => aff_text_raw(&child, &mut self.text),

                // Other elements, such as <break>, <email> and <phone>, end the text
                _ => self.flush_text(),
            }
        }
    }

    /// Whether nothing has been collected for the name or address yet
    fn is_empty(&self) -> bool {
        self.name.is_empty() && self.address.is_empty() && self.text.trim().is_empty()
    }

    fn push_identifier(&mut self, node: &Node) {
        let id_type = node.attribute("institution-id-type");
        if matches!(id_type, Some("ror")) {
            self.ror = node.text().map(String::from);
        } else if let Some(value) = non_empty_text_deep(node) {
            push_identifier(
                &mut self.identifiers,
                id_type.map(String::from),
                None,
                &value,
            );
        }
    }

    fn push_name(&mut self, node: &Node) {
        self.flush_text();
        if let Some(text) = aff_text(node) {
            self.name.push(text);
        }
    }

    fn push_address(&mut self, node: &Node) {
        self.flush_text();
        if let Some(text) = aff_text(node) {
            self.address.push(text);
        }
    }

    /// Add any pending text to the address
    fn flush_text(&mut self) {
        if let Some(text) = trim_aff_text(&std::mem::take(&mut self.text)) {
            self.address.push(text);
        }
    }
}

/// Whether a node within an `<aff>` is a footnote, or a marker, whose text is
/// not part of the affiliation
fn is_aff_marker(node: &Node) -> bool {
    match node.tag_name().name() {
        "label" | "fn" | "index-term" | "target" => true,
        "xref" => matches!(
            node.attribute("ref-type"),
            Some("fn" | "table-fn" | "author-notes" | "aff" | "corresp")
        ),
        _ => false,
    }
}

/// Collect the text of a node within an `<aff>`, skipping markers
fn aff_text_raw(node: &Node, text: &mut String) {
    if node.is_text() {
        text.push_str(node.text().unwrap_or_default());
    } else if node.has_tag_name("alternatives") {
        // Alternatives are the same content in different forms
        if let Some(first) = node.children().find(Node::is_element) {
            aff_text_raw(&first, text);
        }
    } else if !is_aff_marker(node) {
        for child in node.children() {
            aff_text_raw(&child, text);
        }
    }
}

/// Get the text of a node within an `<aff>`, skipping markers
fn aff_text(node: &Node) -> Option<String> {
    let mut text = String::new();
    aff_text_raw(node, &mut text);
    trim_aff_text(&text)
}

/// Collapse whitespace, and trim separators, in a part of an `<aff>`
fn trim_aff_text(text: &str) -> Option<String> {
    const TRIM_CHARS: &[char] = &[',', '.', ';', ' '];

    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let text = text.trim_matches(TRIM_CHARS);
    (!text.is_empty()).then(|| text.to_string())
}

/// Decode a `<kwd-group>` element
///
/// Each `<kwd>` becomes a keyword of all of its text, so that formatting
/// within it (e.g. an italicized species name) does not lose any words.
fn decode_kwd_group(path: &str, node: &Node, article: &mut Article, losses: &mut DecodeContext) {
    record_attrs_lost(path, node, [], losses);

    let mut keywords = Vec::new();
    for child in node.children() {
        let tag = child.tag_name().name();
        if tag == "kwd" {
            record_attrs_lost(&extend_path(path, tag), &child, [], losses);
            keywords.extend(non_empty_text_deep(&child));
        } else {
            record_node_lost(path, &child, losses);
        }
    }

    if !keywords.is_empty() {
        article
            .options
            .keywords
            .get_or_insert_default()
            .extend(keywords);
    }
}

/// Decode a `<notes>` element to blocks that will be appended to the content of
/// the article
///
/// Some JATS has `<notes>` elements that are merely wrappers around other
/// `<notes>`, or around footnote groups, and have no `notes-type` or `<title>`
/// child. Such a wrapper is transparent: its supported descendants are decoded
/// in place rather than the whole wrapper being discarded.
pub fn decode_notes(path: &str, node: &Node, article: &mut Article, losses: &mut DecodeContext) {
    let section_type = section_type(path, node, "notes-type", [], losses);

    if section_type.is_none() {
        for child in node.children() {
            let tag = child.tag_name().name();
            let child_path = extend_path(path, tag);
            match tag {
                "notes" => decode_notes(&child_path, &child, article, losses),
                _ => {
                    let mut blocks = decode_blocks(path, std::iter::once(child), losses, 1);
                    article.content.append(&mut blocks);
                }
            };
        }
    } else {
        let content = decode_blocks(path, node.children(), losses, 1);
        article.content.push(Block::Section(Section {
            section_type,
            content,
            ..Default::default()
        }));
    }
}
