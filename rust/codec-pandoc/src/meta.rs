use pandoc_types::definition::{self as pandoc};

use stencila_codec::stencila_schema::*;
use stencila_codec_text_trait::to_text;

use crate::{
    blocks::blocks_from_pandoc,
    inlines::{inlines_from_pandoc, inlines_to_pandoc, string_from_pandoc_inlines},
    shared::{PandocDecodeContext, PandocEncodeContext},
};

pub(super) fn string_to_meta_value(string: &str) -> pandoc::MetaValue {
    pandoc::MetaValue::MetaString(string.into())
}

pub(super) fn string_from_meta_value(meta: pandoc::MetaValue) -> String {
    match meta {
        pandoc::MetaValue::MetaBool(bool) => bool.to_string(),
        pandoc::MetaValue::MetaInlines(inlines) => string_from_pandoc_inlines(inlines),
        pandoc::MetaValue::MetaString(string) => string,
        _ => String::new(),
    }
}

/// Pandoc accepts both a single author and a list of authors. Structured
/// entries commonly store the display name under the `name` key.
pub(super) fn authors_from_meta(
    meta: pandoc::MetaValue,
    context: &mut PandocDecodeContext,
) -> Option<Vec<Author>> {
    use pandoc::MetaValue::*;

    let values = match meta {
        MetaList(values) => values,
        single => vec![single],
    };
    let mut authors = Vec::new();
    for value in values {
        let value = match value {
            MetaMap(mut fields) => {
                let Some(name) = fields.remove("name") else {
                    context.losses.add("Article.authors");
                    continue;
                };
                if !fields.is_empty() {
                    context.losses.add("Article.authors");
                }
                name
            }
            other => other,
        };
        let name = match value {
            MetaString(name) => name,
            MetaInlines(inlines) => string_from_pandoc_inlines(inlines),
            MetaBlocks(blocks) => to_text(&blocks_from_pandoc(blocks, context)),
            _ => {
                context.losses.add("Article.authors");
                continue;
            }
        };
        if !name.trim().is_empty() {
            authors.push(Author::Person(Person::from(name.trim())));
        }
    }
    (!authors.is_empty()).then_some(authors)
}

pub(super) fn inlines_to_meta_inlines(
    property: NodeProperty,
    inlines: &[Inline],
    context: &mut PandocEncodeContext,
) -> pandoc::MetaValue {
    pandoc::MetaValue::MetaInlines(inlines_to_pandoc(property, inlines, context))
}

pub(super) fn inlines_from_meta_inlines(
    meta: pandoc::MetaValue,
    context: &mut PandocDecodeContext,
) -> Vec<Inline> {
    match meta {
        pandoc::MetaValue::MetaInlines(inlines) => inlines_from_pandoc(inlines, context),
        pandoc::MetaValue::MetaString(text) => vec![Inline::Text(Text::from(text))],
        _ => Vec::new(),
    }
}
