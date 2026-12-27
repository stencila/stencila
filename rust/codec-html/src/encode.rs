use html_escape::{encode_double_quoted_attribute, encode_text};
use stencila_codec::{
    EncodeInfo, EncodeOptions,
    eyre::Result,
    stencila_schema::{Node, Primitive},
};
use stencila_codec_html_trait::{HtmlCodec as _, HtmlEncodeContext};
use stencila_codec_text_trait::to_text;

/// Encode a Stencila Schema [`Node`] to HTML.
pub(super) fn encode(node: &Node, options: Option<EncodeOptions>) -> Result<(String, EncodeInfo)> {
    let EncodeOptions {
        compact,
        standalone,
        ..
    } = options.unwrap_or_default();

    let mut context = HtmlEncodeContext::default();

    let html = node.to_html(&mut context);
    let html = if standalone == Some(true) {
        let mut lang = String::new();
        let mut title = None;
        if let Node::Article(article) = node {
            title = article
                .title
                .as_ref()
                .map(to_text)
                .filter(|title| !title.trim().is_empty());
            // Use extra.lang because Article has no dedicated language field.
            if let Some(extra) = &article.options.extra
                && let Some(Primitive::String(value)) = extra.get("lang")
            {
                lang = format!(r#" lang="{}""#, encode_double_quoted_attribute(value));
            }
        }
        let title = encode_text(title.as_deref().unwrap_or("Untitled"));
        format!(
            "<!DOCTYPE html><html{lang}><head><title>{title}</title></head><body>{html}</body></html>"
        )
    } else {
        html
    };

    let html = match compact {
        Some(true) | None => html,
        Some(false) => indent(&html)?,
    };

    Ok((
        html,
        EncodeInfo {
            losses: context.losses,
            ..Default::default()
        },
    ))
}

/// Indent only containers whose children are blocks. The whitespace inside
/// paragraphs, preformatted text and custom elements belongs to the document.
fn indent(html: &str) -> Result<String> {
    use quick_xml::{
        Reader, Writer,
        events::{BytesText, Event},
    };

    let mut reader = Reader::from_str(html);
    let mut writer = Writer::new_with_indent(Vec::with_capacity(html.len()), b' ', 2);
    loop {
        match reader.read_event()? {
            Event::Eof => break,
            Event::Start(start) if !is_container(start.name().as_ref()) => {
                let inner = reader.read_text(start.name())?;
                writer.write_event(Event::Start(start.borrow()))?;
                writer.write_event(Event::Text(BytesText::from_escaped(inner)))?;
                writer.write_event(Event::End(start.to_end()))?;
            }
            event => writer.write_event(event)?,
        }
    }
    Ok(String::from_utf8(writer.into_inner())?)
}

fn is_container(name: &[u8]) -> bool {
    matches!(
        name,
        b"html"
            | b"head"
            | b"body"
            | b"article"
            | b"section"
            | b"main"
            | b"header"
            | b"footer"
            | b"blockquote"
            | b"ul"
            | b"ol"
            | b"table"
            | b"thead"
            | b"tbody"
            | b"tfoot"
            | b"tr"
    )
}
