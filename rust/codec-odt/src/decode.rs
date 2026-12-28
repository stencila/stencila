use std::{collections::HashMap, fs::File, io::Read, path::Path};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use roxmltree::Document;
use zip::{ZipArchive, result::ZipError};

use stencila_codec::{
    DecodeInfo, Losses,
    eyre::Result,
    stencila_format::Format,
    stencila_schema::{
        Article, Author, Block, Inline, Node, VisitorMut, WalkControl,
        shortcuts::{p, t},
    },
};
use stencila_codec_text_trait::to_text;

const MANIFEST: &str = "urn:oasis:names:tc:opendocument:xmlns:manifest:1.0";
const OFFICE: &str = "urn:oasis:names:tc:opendocument:xmlns:office:1.0";
const TEXT: &str = "urn:oasis:names:tc:opendocument:xmlns:text:1.0";
const STYLE: &str = "urn:oasis:names:tc:opendocument:xmlns:style:1.0";
const META: &str = "urn:oasis:names:tc:opendocument:xmlns:meta:1.0";
const DC: &str = "http://purl.org/dc/elements/1.1/";

fn read_xml(zip: &mut ZipArchive<File>, name: &str) -> Result<Option<String>> {
    let mut xml = String::new();
    match zip.by_name(name) {
        Ok(mut part) => part.read_to_string(&mut xml)?,
        Err(ZipError::FileNotFound) => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    Ok(Some(xml))
}

pub(super) fn restore(
    path: &Path,
    node: &mut Node,
    info: &mut DecodeInfo,
    extract_media: bool,
) -> Result<()> {
    let mut zip = ZipArchive::new(File::open(path)?)?;
    if let Node::Article(article) = node {
        if let Some(xml) = read_xml(&mut zip, "content.xml")? {
            front_matter(article, &Document::parse(&xml)?);
        }
        if let Some(xml) = read_xml(&mut zip, "meta.xml")? {
            metadata(article, &Document::parse(&xml)?);
        }
    }
    if extract_media {
        return Ok(());
    }

    // Pandoc returns paths within the archive. Resolve them against the
    // archive, retaining the original bytes, including for vector images.
    let manifest = read_xml(&mut zip, "META-INF/manifest.xml")?;
    let manifest = manifest.as_deref().map(Document::parse).transpose()?;
    let types = manifest
        .iter()
        .flat_map(|doc| doc.descendants())
        .filter_map(|entry| {
            let name = entry.attribute((MANIFEST, "full-path"))?;
            let mime = entry.attribute((MANIFEST, "media-type"))?;
            mime.starts_with("image/").then_some((name, mime))
        })
        .collect();
    Images {
        zip,
        types,
        losses: &mut info.losses,
    }
    .walk(node);
    Ok(())
}

/// Pandoc flattens title, author and date paragraphs into the body and
/// discards section names. Match only the leading blocks with those styles.
fn front_matter(article: &mut Article, doc: &Document) {
    let Some(body) = doc
        .descendants()
        .find(|node| node.has_tag_name((OFFICE, "text")))
    else {
        return;
    };
    let parents: HashMap<_, _> = doc
        .descendants()
        .filter(|node| node.has_tag_name((STYLE, "style")))
        .filter_map(|style| {
            Some((
                style.attribute((STYLE, "name"))?,
                style.attribute((STYLE, "parent-style-name"))?,
            ))
        })
        .collect();
    let elements = body
        .children()
        .filter(|node| node.is_element() && !node.has_tag_name((TEXT, "sequence-decls")));
    let mut count = 0;
    for (element, block) in elements.zip(&mut article.content) {
        if element.has_tag_name((TEXT, "section"))
            && element.attribute((TEXT, "name")) == Some("abstract")
            && let Block::StyledBlock(section) = block
        {
            article.r#abstract = Some(std::mem::take(&mut section.content));
            count += 1;
            break;
        }
        let Block::Paragraph(para) = block else { break };
        if !element.has_tag_name((TEXT, "p")) {
            break;
        }
        let style = element.attribute((TEXT, "style-name")).unwrap_or_default();
        let style = parents.get(style).copied().unwrap_or(style);
        if matches!(style, "Title" | "Author" | "Date") && para.content.is_empty() {
            count += 1;
            continue;
        }
        match style {
            "Title" if article.title.is_none() => {
                article.title = Some(std::mem::take(&mut para.content))
            }
            "Author" => {
                let Ok(author) = to_text(&para.content).parse() else {
                    break;
                };
                article.authors.get_or_insert_default().push(author);
            }
            "Date" if article.date_published.is_none() => {
                let Ok(date) = to_text(&para.content).parse() else {
                    break;
                };
                article.date_published = Some(date);
            }
            _ => break,
        }
        count += 1;
    }
    article.content.drain(..count);
}

/// Fall back to document properties for documents without visible front
/// matter. The standard dc:date is the modification time, not publication.
fn metadata(article: &mut Article, doc: &Document) {
    let property = |tag| {
        doc.descendants()
            .find(|node| node.has_tag_name(tag))
            .and_then(|node| node.text())
            .map(str::trim)
            .filter(|text| !text.is_empty())
    };
    let custom = |name| {
        doc.descendants()
            .find(|node| {
                node.has_tag_name((META, "user-defined"))
                    && node.attribute((META, "name")) == Some(name)
            })
            .and_then(|node| node.text())
            .map(str::trim)
            .filter(|text| !text.is_empty())
    };
    if article.title.is_none()
        && let Some(title) = property((DC, "title"))
    {
        article.title = Some(vec![t(title)]);
    }
    if article.authors.is_none()
        && let Some(names) =
            property((META, "initial-creator")).or_else(|| property((DC, "creator")))
    {
        let authors: Vec<Author> = names
            .split(';')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .filter_map(|s| s.parse().ok())
            .collect();
        if !authors.is_empty() {
            article.authors = Some(authors);
        }
    }
    if article.date_published.is_none() {
        article.date_published = custom("date").and_then(|date| date.parse().ok());
    }
    if article.r#abstract.is_none()
        && let Some(text) = custom("abstract")
    {
        article.r#abstract = Some(vec![p([t(text)])]);
    }
    let keywords: Vec<_> = doc
        .descendants()
        .filter(|node| node.has_tag_name((META, "keyword")))
        .filter_map(|node| node.text())
        .flat_map(|text| text.split(','))
        .map(str::trim)
        .filter(|keyword| !keyword.is_empty())
        .map(String::from)
        .collect();
    if !keywords.is_empty() {
        article.options.keywords = Some(keywords);
    }
}

struct Images<'a> {
    zip: ZipArchive<File>,
    types: HashMap<&'a str, &'a str>,
    losses: &'a mut Losses,
}

impl Images<'_> {
    fn embed(&mut self, url: &mut String) {
        let name = url.strip_prefix("./").unwrap_or(url);
        let mime = if let Some(mime) = self.types.get(name) {
            mime.to_string()
        } else if name.starts_with("Pictures/") {
            match Format::from_url(name) {
                Format::Svg => "image/svg+xml".to_string(),
                format if format.is_image() => format.media_type(),
                _ => return self.losses.add("ImageObject.contentUrl"),
            }
        } else {
            return;
        };
        let mut bytes = Vec::new();
        if let Ok(mut part) = self.zip.by_name(name)
            && part.read_to_end(&mut bytes).is_ok()
        {
            *url = format!("data:{mime};base64,{}", STANDARD.encode(bytes));
        } else {
            self.losses.add("ImageObject.contentUrl");
        }
    }
}

impl VisitorMut for Images<'_> {
    fn visit_block(&mut self, block: &mut Block) -> WalkControl {
        if let Block::ImageObject(image) = block {
            self.embed(&mut image.content_url);
        }
        WalkControl::Continue
    }

    fn visit_inline(&mut self, inline: &mut Inline) -> WalkControl {
        if let Inline::ImageObject(image) = inline {
            self.embed(&mut image.content_url);
        }
        WalkControl::Continue
    }
}
