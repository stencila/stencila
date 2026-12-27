/// tl matches closing and void tags case-sensitively, and treats markup
/// inside scripts and styles as children. Normalize those cases before
/// parsing, preserving the original spelling of text and attribute values.
pub(super) fn tags(mut html: &str) -> String {
    let mut output = String::with_capacity(html.len());
    while let Some((text, tail)) = html.split_once('<') {
        output.push_str(text);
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
            break;
        };
        let name_end = tag[..end]
            .find(|c: char| c.is_ascii_whitespace() || c == '/')
            .unwrap_or(end);
        let name = &tag[..name_end];
        output.push_str(if closing { "</" } else { "<" });
        let start = output.len();
        output.push_str(name);
        output[start..].make_ascii_lowercase();
        if closing {
            output.push('>');
        } else {
            output.push_str(&tag[name_end..=end]);
        }
        html = &tag[end + 1..];

        if !closing
            && !tag[..end].ends_with('/')
            && (name.eq_ignore_ascii_case("script") || name.eq_ignore_ascii_case("style"))
        {
            html = html
                .match_indices("</")
                .find_map(|(index, _)| {
                    let rest = &html[index + 2..];
                    let candidate = rest.get(..name.len())?;
                    (candidate.eq_ignore_ascii_case(name)
                        && rest[name.len()..]
                            .starts_with(|c: char| c == '>' || c.is_ascii_whitespace()))
                    .then_some(&html[index..])
                })
                .unwrap_or_default();
        }
    }
    output.push_str(html);
    output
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
