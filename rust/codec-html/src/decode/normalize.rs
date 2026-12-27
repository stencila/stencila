use std::borrow::Cow;

/// tl matches closing and void tags case-sensitively, and treats markup
/// inside scripts and styles as children. Normalize those cases and supply
/// common omitted end tags before building the DOM with tl.
pub(super) fn tags(mut html: &str) -> String {
    let mut output = String::with_capacity(html.len());
    let mut open = Vec::<Cow<'_, str>>::new();
    loop {
        let split = html.split_once('<');
        let text = split.map_or(html, |(text, _)| text);
        if open.last().is_some_and(|name| name == "head") && !text.trim_ascii().is_empty() {
            output.push_str("</head>");
            open.pop();
        }
        output.push_str(text);
        let Some((_, tail)) = split else { break };
        html = tail;
        if let Some(comment) = tail.strip_prefix("!--") {
            html = comment.split_once("-->").map_or("", |(_, rest)| rest);
            continue;
        }

        let closing = tail.starts_with('/');
        let tag = tail.strip_prefix('/').unwrap_or(tail);
        if !tag.starts_with(|c: char| c.is_ascii_alphabetic() || matches!(c, '!' | '?')) {
            output.push_str("&lt;");
            continue;
        }
        let Some(end) = tag_end(tag) else {
            output.push('<');
            output.push_str(tail);
            break;
        };
        // Declarations and processing instructions are not HTML elements.
        if tag.starts_with(['!', '?']) {
            html = &tag[end + 1..];
            continue;
        }
        let name_end = tag[..end]
            .find(|c: char| c.is_ascii_whitespace() || c == '/')
            .unwrap_or(end);
        let mut name = Cow::Borrowed(&tag[..name_end]);
        if name.bytes().any(|byte| byte.is_ascii_uppercase()) {
            name.to_mut().make_ascii_lowercase();
        }
        while let Some(last) = open.last() {
            if closing && *last == name {
                open.pop();
                break;
            }
            if !implicitly_closed(last, &name, closing) {
                break;
            }
            output.push_str("</");
            output.push_str(last);
            output.push('>');
            open.pop();
        }
        output.push_str(if closing { "</" } else { "<" });
        output.push_str(&name);
        let self_closing = !closing && attributes(&tag[name_end..end], &mut output);
        output.push('>');
        html = &tag[end + 1..];

        if !closing && !self_closing && matches!(name.as_ref(), "script" | "style") {
            html = html
                .match_indices("</")
                .find_map(|(index, _)| {
                    let rest = &html[index + 2..];
                    let candidate = rest.get(..name.len())?;
                    (candidate.eq_ignore_ascii_case(&name)
                        && rest[name.len()..]
                            .starts_with(|c: char| c == '>' || c.is_ascii_whitespace()))
                    .then_some(&html[index..])
                })
                .unwrap_or_default();
        }
        // Track optional end tags and the containers that delimit their scope.
        if !closing && !self_closing && TRACKED.contains(&name.as_ref()) {
            open.push(name);
        }
    }
    output
}

/// tl can consume the next attribute after a boolean attribute and
/// treats a slash in an unquoted URL as the end of the tag. Give all
/// attributes a quoted value, preserving case and entities in values.
fn attributes(mut rest: &str, output: &mut String) -> bool {
    loop {
        rest = rest.trim_ascii_start();
        if rest.is_empty() {
            return false;
        }
        if rest == "/" {
            // Without the space, tl includes the slash in the tag name.
            output.push_str(" /");
            return true;
        }

        let end = rest
            .find(|c: char| c.is_ascii_whitespace() || matches!(c, '=' | '/'))
            .unwrap_or(rest.len());
        if end == 0 {
            // Skip a stray '=' or '/' in a malformed tag.
            rest = &rest[1..];
            continue;
        }
        output.push(' ');
        let start = output.len();
        output.push_str(&rest[..end]);
        output[start..].make_ascii_lowercase();
        rest = rest[end..].trim_ascii_start();
        let Some(after) = rest.strip_prefix('=') else {
            output.push_str("=\"\"");
            continue;
        };
        output.push('=');
        rest = after.trim_ascii_start();
        if let Some(quote @ ('"' | '\'')) = rest.chars().next() {
            let Some(end) = rest[1..].find(quote) else {
                output.push_str(rest);
                return false;
            };
            let (quoted, tail) = rest.split_at(end + 2);
            output.push_str(quoted);
            rest = tail;
        } else {
            let end = rest
                .find(|c: char| c.is_ascii_whitespace())
                .unwrap_or(rest.len());
            let (value, tail) = rest.split_at(end);
            output.push('"');
            output.push_str(value);
            output.push('"');
            rest = tail;
        }
    }
}

const TRACKED: &[&str] = &[
    "head", "template", "noscript", "title", "p", "ol", "ul", "li", "table", "thead", "tbody",
    "tfoot", "tr", "th", "td",
];

const HEAD_CONTENT: &[&str] = &[
    "base", "link", "meta", "noscript", "script", "style", "template", "title",
];

pub(super) const PARAGRAPH_BOUNDARIES: &[&str] = &[
    "address",
    "article",
    "aside",
    "blockquote",
    "details",
    "dialog",
    "div",
    "dl",
    "dt",
    "dd",
    "fieldset",
    "figure",
    "figcaption",
    "footer",
    "form",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "header",
    "hgroup",
    "hr",
    "li",
    "main",
    "menu",
    "nav",
    "ol",
    "p",
    "pre",
    "search",
    "section",
    "table",
    "ul",
    "td",
    "th",
    "tr",
];

/// tl requires explicit end tags even where HTML allows the end tag
/// to be omitted before a sibling or at the end of its parent.
fn implicitly_closed(open: &str, next: &str, closing: bool) -> bool {
    let ends_group = matches!(next, "thead" | "tbody" | "tfoot") || (closing && next == "table");
    match open {
        "head" => !closing && !HEAD_CONTENT.contains(&next),
        "thead" | "tbody" | "tfoot" => ends_group,
        "tr" => next == "tr" || ends_group,
        "td" | "th" => matches!(next, "td" | "th" | "tr") || ends_group,
        "li" => next == "li" || (closing && matches!(next, "ol" | "ul")),
        "p" => {
            ends_group
                || PARAGRAPH_BOUNDARIES.contains(&next)
                || (closing
                    && matches!(next, "body" | "html" | "template" | "noscript" | "caption"))
        }
        _ => false,
    }
}

/// Find the closing bracket outside of quoted attributes.
fn tag_end(tag: &str) -> Option<usize> {
    let mut quote = None;
    for (index, c) in tag.char_indices() {
        match quote {
            Some(q) if q == c => quote = None,
            None if matches!(c, '\'' | '"') => quote = Some(c),
            None if c == '>' => return Some(index),
            _ => {}
        }
    }
    None
}
