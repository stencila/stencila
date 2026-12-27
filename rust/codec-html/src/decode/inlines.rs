use html_escape::decode_html_entities;
use stencila_codec::stencila_schema::{
    Block, CodeInline, Emphasis, ImageObject, Inline, Link, QuoteInline, Strikeout, Strong,
    StyledInline, Subscript, Superscript, Underline,
    shortcuts::{p, t},
};
use tl::HTMLTag;

use super::{Decoder, attr, ignore};

/// Collapse HTML whitespace across text and formatting boundaries. Keep
/// edge spaces pending until we know whether more content follows.
#[derive(Default)]
pub(super) struct Inlines {
    content: Vec<Inline>,
    leading_space: bool,
    trailing_space: bool,
}

impl Inlines {
    pub(super) fn decode(decoder: &mut Decoder, tag: &HTMLTag) -> Vec<Inline> {
        let mut run = Self::default();
        run.extend(decoder, tag);
        run.content
    }

    fn extend(&mut self, decoder: &mut Decoder, tag: &HTMLTag) {
        let parser = decoder.parser;
        for child in tag
            .children()
            .top()
            .iter()
            .filter_map(|handle| handle.get(parser))
        {
            if let Some(text) = child.as_raw() {
                self.text(&text.as_utf8_str());
            } else if let Some(tag) = child.as_tag() {
                let name = tag.name().as_utf8_str();
                if !ignore(&name) && !self.element(decoder, tag, &name) {
                    decoder.losses.add(&name);
                    self.extend(decoder, tag);
                }
            }
        }
    }

    pub(super) fn finish(&mut self, blocks: &mut Vec<Block>) {
        let run = std::mem::take(self);
        if !run.content.is_empty() {
            blocks.push(p(run.content));
        }
    }

    fn append(&mut self, text: &str) {
        if let Some(Inline::Text(previous)) = self.content.last_mut() {
            previous.value.push_str(text);
        } else {
            self.content.push(t(text));
        }
    }

    fn space(&mut self) {
        if self.content.is_empty() {
            self.leading_space = true;
        } else if !matches!(self.content.last(), Some(Inline::Text(text)) if text.value.ends_with('\n'))
        {
            self.trailing_space = true;
        }
    }

    fn flush_space(&mut self) {
        if self.trailing_space {
            self.append(" ");
            self.trailing_space = false;
        }
    }

    pub(super) fn text(&mut self, raw: &str) {
        let decoded = decode_html_entities(raw);
        for part in decoded.split_inclusive(|c: char| c.is_ascii_whitespace()) {
            let word = part.trim_ascii_end();
            if !word.is_empty() {
                self.flush_space();
                self.append(word);
            }
            if word.len() < part.len() {
                self.space();
            }
        }
    }

    fn wrap(
        &mut self,
        decoder: &mut Decoder,
        tag: &HTMLTag,
        wrap: impl FnOnce(Vec<Inline>) -> Inline,
    ) {
        let mut nested = Self::default();
        nested.extend(decoder, tag);
        if nested.leading_space {
            self.space();
        }
        self.flush_space();
        self.content.push(wrap(nested.content));
        self.trailing_space = nested.trailing_space;
    }

    /// Return false for unrecognized elements so the caller can handle
    /// block children or transparently traverse an unknown inline wrapper.
    pub(super) fn element(&mut self, decoder: &mut Decoder, tag: &HTMLTag, name: &str) -> bool {
        macro_rules! mark {
            ($variant:ident) => {{
                decoder.attributes(tag, &["id"]);
                self.wrap(decoder, tag, |content| {
                    Inline::$variant($variant {
                        id: attr(tag, "id"),
                        content,
                        ..Default::default()
                    })
                });
            }};
        }

        match name {
            "em" | "i" => mark!(Emphasis),
            "q" => mark!(QuoteInline),
            "strong" | "bold" | "b" => mark!(Strong),
            "u" => mark!(Underline),
            "sup" => mark!(Superscript),
            "sub" => mark!(Subscript),
            "s" | "del" | "strike" => mark!(Strikeout),
            "br" => {
                decoder.attributes(tag, &[]);
                self.trailing_space = false;
                self.append("\n");
            }
            "code" => {
                decoder.attributes(tag, &["id", "class", "data-programming-language"]);
                let mut text = String::new();
                decoder.code_text(tag, &mut text);
                self.flush_space();
                self.content.push(Inline::CodeInline(CodeInline {
                    id: attr(tag, "id"),
                    code: text.into(),
                    programming_language: decoder.language(tag),
                    ..Default::default()
                }));
            }
            "img" => {
                decoder.attributes(tag, &["id", "src", "title", "alt"]);
                self.flush_space();
                self.content.push(decode_img(tag));
            }
            "a" => {
                decoder.attributes(tag, &["id", "href", "title", "rel"]);
                self.wrap(decoder, tag, |content| decode_a(tag, content));
            }
            "span" => {
                decoder.attributes(tag, &["id", "class", "style"]);
                let id = attr(tag, "id");
                let style = attr(tag, "style");
                let classes = attr(tag, "class");
                if id.is_none() && style.is_none() && classes.is_none() {
                    self.extend(decoder, tag);
                } else {
                    self.wrap(decoder, tag, |content| {
                        let mut span = StyledInline {
                            id,
                            content,
                            style_language: style.as_ref().map(|_| "css".into()),
                            code: style.unwrap_or_default().into(),
                            ..Default::default()
                        };
                        span.options.class_list = classes;
                        Inline::StyledInline(span)
                    });
                }
            }
            _ => return false,
        }
        true
    }
}

/// Decode an <a> element into a [`Link`] node
fn decode_a(tag: &HTMLTag, content: Vec<Inline>) -> Inline {
    Inline::Link(Link {
        id: attr(tag, "id"),
        target: attr(tag, "href").unwrap_or_default(),
        content,
        title: attr(tag, "title"),
        rel: attr(tag, "rel"),
        ..Default::default()
    })
}

fn decode_img(tag: &HTMLTag) -> Inline {
    Inline::ImageObject(ImageObject {
        id: attr(tag, "id"),
        content_url: attr(tag, "src").unwrap_or_default(),
        caption: attr(tag, "alt").map(|value| vec![t(value)]),
        title: attr(tag, "title").map(|value| vec![t(value)]),
        ..Default::default()
    })
}
