mod inlines;
mod normalize;
mod table;

use html_escape::decode_html_entities;
use inlines::Inlines;
use tl::{HTMLTag, NodeHandle, Parser, ParserOptions, parse};

use stencila_codec::{
    DecodeInfo, DecodeOptions, Losses,
    eyre::Result,
    stencila_schema::{
        Article, Block, CodeBlock, Figure, Heading, List, ListItem, ListOrder, Node, Object,
        Paragraph, Primitive, QuoteBlock, Section, StyledBlock, ThematicBreak, shortcuts::t,
    },
};

/// Decode an HTML document or fragment into an [`Article`].
pub fn decode(html: &str, _options: Option<DecodeOptions>) -> Result<(Node, DecodeInfo)> {
    let source = normalize::tags(html);
    let dom = parse(&source, ParserOptions::default())?;
    let parser = dom.parser();
    let mut decoder = Decoder {
        parser,
        losses: Losses::none(),
    };
    let html = find_tag(parser, dom.children(), "html");
    if let Some(tag) = html {
        decoder.attributes(tag, &["lang"]);
    }
    let roots = html.map(HTMLTag::children);
    let roots = roots
        .as_ref()
        .map_or(dom.children(), |children| children.top().as_slice());
    let body = find_tag(parser, roots, "body");
    if let Some(body) = body {
        decoder.attributes(body, &["id", "lang"]);
    }
    let body_children = body.map(HTMLTag::children);
    let nodes = body_children
        .as_ref()
        .map_or(roots, |children| children.top().as_slice());

    // The HTML encoder wraps the document in an article element. Only
    // promote its ID when doing so cannot hide another target or sibling.
    let mut id = body.and_then(|tag| attr(tag, "id"));
    let content = if id.is_none()
        && let Some(wrapper) = sole_article(parser, nodes)
    {
        id = attr(wrapper, "id");
        decoder.attributes(wrapper, &["id"]);
        decoder.blocks(wrapper.children().top().as_slice())
    } else {
        decoder.blocks(nodes)
    };

    let mut article = Article::new(content);
    article.id = id;
    let title = match find_tag(parser, roots, "head") {
        Some(head) => find_tag(parser, head.children().top().as_slice(), "title"),
        None => find_tag(parser, roots, "title"),
    };
    if let Some(title) = title {
        article.title = Some(vec![t(
            decode_html_entities(&title.inner_text(parser)).into_owned()
        )]);
    }
    if let Some(lang) = body
        .and_then(|tag| attr(tag, "lang"))
        .or_else(|| html.and_then(|tag| attr(tag, "lang")))
    {
        article.options.extra = Some(Object::from([("lang", Primitive::String(lang))]));
    }
    Ok((
        Node::Article(article),
        DecodeInfo {
            losses: decoder.losses,
            ..Default::default()
        },
    ))
}

fn sole_article<'a>(parser: &'a Parser<'a>, nodes: &[NodeHandle]) -> Option<&'a HTMLTag<'a>> {
    let mut visible = nodes
        .iter()
        .filter_map(|handle| handle.get(parser))
        .filter(|node| {
            node.as_raw()
                .is_some_and(|text| !text.as_utf8_str().trim_ascii().is_empty())
                || node
                    .as_tag()
                    .is_some_and(|tag| !ignore(&tag.name().as_utf8_str()))
        });
    let first = visible.next()?.as_tag()?;
    (first.name().as_utf8_str() == "article" && visible.next().is_none()).then_some(first)
}

fn find_tag<'a>(
    parser: &'a Parser<'a>,
    nodes: &[NodeHandle],
    name: &str,
) -> Option<&'a HTMLTag<'a>> {
    nodes
        .iter()
        .filter_map(|handle| handle.get(parser)?.as_tag())
        .find(|tag| tag.name().as_utf8_str().eq_ignore_ascii_case(name))
}

fn attr(tag: &HTMLTag, name: &'static str) -> Option<String> {
    tag.attributes()
        .get(name)
        .flatten()
        .map(|value| decode_html_entities(&value.as_utf8_str()).into_owned())
}

fn ignore(name: &str) -> bool {
    matches!(
        name,
        "head" | "title" | "style" | "script" | "template" | "noscript" | "meta" | "link" | "base"
    )
}

struct Decoder<'a> {
    parser: &'a Parser<'a>,
    losses: Losses,
}

impl Decoder<'_> {
    fn attributes(&mut self, tag: &HTMLTag, supported: &[&str]) {
        for (key, _) in tag.attributes().iter() {
            if !supported.contains(&key.as_ref()) {
                self.losses
                    .add(format!("{}@{}", tag.name().as_utf8_str(), key));
            }
        }
    }

    fn language(&mut self, tag: &HTMLTag) -> Option<String> {
        let classes = attr(tag, "class").unwrap_or_default();
        let language = classes.split_ascii_whitespace().find_map(|class| {
            class
                .strip_prefix("language-")
                .filter(|lang| !lang.is_empty())
        });
        if classes.split_ascii_whitespace().count() > usize::from(language.is_some()) {
            self.losses
                .add(format!("{}@class", tag.name().as_utf8_str()));
        }
        language
            .map(String::from)
            .or_else(|| attr(tag, "data-programming-language"))
    }

    fn code_text(&mut self, tag: &HTMLTag, text: &mut String) {
        let parser = self.parser;
        for child in tag
            .children()
            .top()
            .iter()
            .filter_map(|handle| handle.get(parser))
        {
            if let Some(raw) = child.as_raw() {
                text.push_str(&decode_html_entities(&raw.as_utf8_str()));
            } else if let Some(tag) = child.as_tag() {
                let name = tag.name().as_utf8_str();
                match name.as_ref() {
                    "br" => text.push('\n'),
                    "code" => self.code_text(tag, text),
                    _ if ignore(&name) => {}
                    _ => {
                        self.losses.add(&name);
                        self.code_text(tag, text);
                    }
                }
            }
        }
    }

    /// Group contiguous phrasing content into an implicit paragraph.
    fn blocks(&mut self, nodes: &[NodeHandle]) -> Vec<Block> {
        let mut blocks = Vec::new();
        let mut run = Inlines::default();
        self.collect_blocks(nodes, &mut blocks, &mut run);
        run.finish(&mut blocks);
        blocks
    }

    fn collect_blocks(&mut self, nodes: &[NodeHandle], blocks: &mut Vec<Block>, run: &mut Inlines) {
        let parser = self.parser;
        for child in nodes.iter().filter_map(|handle| handle.get(parser)) {
            if let Some(text) = child.as_raw() {
                run.text(&text.as_utf8_str());
                continue;
            }
            let Some(tag) = child.as_tag() else { continue };
            let name = tag.name().as_utf8_str();
            if ignore(&name) {
                continue;
            }
            if run.element(self, tag, &name) {
                continue;
            }
            if !normalize::PARAGRAPH_BOUNDARIES.contains(&name.as_ref()) {
                // Transparent wrappers may contain both text and blocks. Reuse
                // the surrounding run until we actually encounter a block.
                self.losses.add(&name);
                self.collect_blocks(tag.children().top().as_slice(), blocks, run);
                continue;
            }
            run.finish(blocks);
            let block = match name.as_ref() {
                "div" | "section" => self.div(tag),
                "article" if attr(tag, "id").is_some() => self.div(tag),
                "ol" | "ul" => self.list(tag, &name),
                "table" => self.table(tag),
                "figure" => self.figure(tag),
                "hr" => {
                    self.attributes(tag, &["id"]);
                    Block::ThematicBreak(ThematicBreak {
                        id: attr(tag, "id"),
                        ..Default::default()
                    })
                }
                "pre" => {
                    self.attributes(tag, &["id", "class", "data-programming-language"]);
                    let mut language = self.language(tag);
                    if let Some(inner) = find_tag(parser, tag.children().top().as_slice(), "code") {
                        self.attributes(inner, &["class", "data-programming-language"]);
                        language = self.language(inner).or(language);
                    }
                    let mut text = String::new();
                    self.code_text(tag, &mut text);
                    Block::CodeBlock(CodeBlock {
                        id: attr(tag, "id"),
                        code: text.into(),
                        programming_language: language,
                        ..Default::default()
                    })
                }
                "blockquote" => {
                    self.attributes(tag, &["id"]);
                    Block::QuoteBlock(QuoteBlock {
                        id: attr(tag, "id"),
                        content: self.blocks(tag.children().top().as_slice()),
                        ..Default::default()
                    })
                }
                "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                    self.attributes(tag, &["id"]);
                    Block::Heading(Heading {
                        id: attr(tag, "id"),
                        level: i64::from(name.as_bytes()[1] - b'0'),
                        content: Inlines::decode(self, tag),
                        ..Default::default()
                    })
                }
                "p" => {
                    self.attributes(tag, &["id"]);
                    Block::Paragraph(Paragraph {
                        id: attr(tag, "id"),
                        content: Inlines::decode(self, tag),
                        ..Default::default()
                    })
                }
                _ => {
                    if name == "article" {
                        self.attributes(tag, &[]);
                    } else {
                        self.losses.add(&name);
                    }
                    blocks.extend(self.blocks(tag.children().top().as_slice()));
                    continue;
                }
            };
            blocks.push(block);
        }
    }

    fn figure(&mut self, tag: &HTMLTag) -> Block {
        self.attributes(tag, &["id"]);
        let mut figure = Figure {
            id: attr(tag, "id"),
            ..Default::default()
        };
        let mut content = Vec::new();
        for handle in tag.children().top().iter() {
            if let Some(caption) = handle.get(self.parser).and_then(tl::Node::as_tag)
                && caption.name().as_utf8_str() == "figcaption"
            {
                if attr(caption, "slot").as_deref() == Some("caption") {
                    self.attributes(caption, &["slot"]);
                } else {
                    self.attributes(caption, &[]);
                }
                figure
                    .caption
                    .get_or_insert_default()
                    .extend(self.blocks(caption.children().top().as_slice()));
            } else {
                content.push(*handle);
            }
        }
        figure.content = self.blocks(&content);
        Block::Figure(figure)
    }

    fn list(&mut self, tag: &HTMLTag, name: &str) -> Block {
        let order = if name == "ol" {
            self.attributes(tag, &["id", "reversed"]);
            if tag.attributes().contains("reversed") {
                ListOrder::Descending
            } else {
                ListOrder::Ascending
            }
        } else {
            self.attributes(tag, &["id"]);
            ListOrder::Unordered
        };
        let parser = self.parser;
        let mut items = Vec::new();
        for child in tag
            .children()
            .top()
            .iter()
            .filter_map(|handle| handle.get(parser)?.as_tag())
        {
            if child.name().as_utf8_str() != "li" {
                self.losses.add(child.name().as_utf8_str());
                continue;
            }
            self.attributes(child, &["id"]);
            items.push(ListItem {
                id: attr(child, "id"),
                content: self.blocks(child.children().top().as_slice()),
                ..Default::default()
            });
        }
        Block::List(List {
            id: attr(tag, "id"),
            order,
            items,
            ..Default::default()
        })
    }

    fn div(&mut self, tag: &HTMLTag) -> Block {
        self.attributes(tag, &["id", "class", "style"]);
        let id = attr(tag, "id");
        let content = self.blocks(tag.children().top().as_slice());
        let style = attr(tag, "style");
        let classes = attr(tag, "class");
        if style.is_none() && classes.is_none() {
            return Block::Section(Section {
                id,
                content,
                ..Default::default()
            });
        }
        let mut block = StyledBlock {
            id,
            content,
            style_language: style.as_ref().map(|_| "css".into()),
            code: style.unwrap_or_default().into(),
            ..Default::default()
        };
        block.options.class_list = classes;
        Block::StyledBlock(block)
    }
}
