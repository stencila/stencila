use std::collections::HashMap;

use pandoc_types::definition::{self as pandoc};

use stencila_codec::{
    DecodeInfo, DecodeOptions, EncodeInfo, EncodeOptions,
    eyre::{Result, bail},
    stencila_format::Format,
    stencila_schema::*,
};

use crate::{
    blocks::{blocks_from_pandoc, blocks_to_pandoc},
    comments::{comments_from_pending, prepare_comments_for_pandoc},
    meta::{
        inlines_from_meta_inlines, inlines_to_meta_inlines, string_from_meta_value,
        string_to_meta_value,
    },
    shared::{PandocDecodeContext, PandocEncodeContext, attrs_empty},
};

pub fn root_to_pandoc(
    root: &Node,
    format: Format,
    options: &Option<EncodeOptions>,
) -> Result<(pandoc::Pandoc, EncodeInfo)> {
    let options = options.clone().unwrap_or_default();
    let mut context = PandocEncodeContext::new(
        format,
        options.render.unwrap_or_default(),
        options.highlight.unwrap_or_default(),
        options.reproducible.unwrap_or_default(),
    );
    // Cloud document links can embed an entire parent (e.g. an if block).
    // Remove hidden outputs before encoding either a chunk or its ancestors.
    let mut copy;
    let root = if context.render
        && context.reproducible
        && matches!(context.format, Format::GDocx | Format::M365Docx)
    {
        copy = root.clone();
        RemoveHiddenOutputs.walk(&mut copy);
        &copy
    } else {
        root
    };
    let pandoc = node_to_pandoc(root, &mut context)?;

    Ok((
        pandoc,
        EncodeInfo {
            losses: context.losses,
            ..Default::default()
        },
    ))
}

struct RemoveHiddenOutputs;

impl VisitorMut for RemoveHiddenOutputs {
    fn visit_block(&mut self, block: &mut Block) -> WalkControl {
        if let Block::CodeChunk(chunk) = block
            && chunk.is_hidden == Some(true)
        {
            chunk.outputs = None;
        }
        WalkControl::Continue
    }
}

pub fn root_from_pandoc(
    pandoc: pandoc::Pandoc,
    format: Format,
    _options: &Option<DecodeOptions>,
) -> Result<(Node, DecodeInfo)> {
    let mut context = PandocDecodeContext {
        format,
        ..Default::default()
    };
    let node = node_from_pandoc(pandoc, &mut context)?;

    Ok((
        node,
        DecodeInfo {
            losses: context.losses,
            ..Default::default()
        },
    ))
}

fn node_to_pandoc(node: &Node, context: &mut PandocEncodeContext) -> Result<pandoc::Pandoc> {
    match node {
        Node::Article(article) => article_to_pandoc(article, context),
        _ => bail!("Unsupported node type: {}", node.node_type()),
    }
}

fn node_from_pandoc(pandoc: pandoc::Pandoc, context: &mut PandocDecodeContext) -> Result<Node> {
    let article = article_from_pandoc(pandoc, context);
    Ok(Node::Article(article))
}

fn article_to_pandoc(
    article: &Article,
    context: &mut PandocEncodeContext,
) -> Result<pandoc::Pandoc> {
    // Set repository and commit in context for file link URL encoding
    context.repository = article.options.repository.clone();
    context.commit = article.options.commit.clone();

    let mut meta = HashMap::new();

    if let Some(title) = &article.title {
        meta.insert(
            "title".into(),
            inlines_to_meta_inlines(NodeProperty::Title, title, context),
        );
    }

    if matches!(context.format, Format::Odt | Format::Latex | Format::Tex)
        && let Some(authors) = &article.authors
    {
        let names = authors
            .iter()
            .map(|author| {
                let name = author.name();
                if name.parse::<Author>().as_ref().ok() != Some(author) {
                    context.losses.add("Article.authors");
                }
                string_to_meta_value(&name)
            })
            .collect();
        meta.insert("author".into(), pandoc::MetaValue::MetaList(names));
    }

    if let Some(date) = &article.date_published {
        meta.insert("date".into(), string_to_meta_value(&date.value.to_string()));
    }

    if let Some(keywords) = &article.options.keywords {
        let mut keywords_meta = Vec::new();
        for keyword in keywords {
            keywords_meta.push(if context.format == Format::Odt {
                // Pandoc only extracts ODT keywords from inline values.
                pandoc::MetaValue::MetaInlines(vec![pandoc::Inline::Str(keyword.clone())])
            } else {
                string_to_meta_value(keyword)
            });
        }
        meta.insert(
            "keywords".into(),
            pandoc::MetaValue::MetaList(keywords_meta),
        );
    }

    if matches!(context.format, Format::Latex | Format::Tex)
        && let Some(content) = &article.r#abstract
    {
        meta.insert(
            "abstract".into(),
            pandoc::MetaValue::MetaBlocks(blocks_to_pandoc(
                NodeProperty::Abstract,
                content,
                context,
            )),
        );
    } else if context.format != Format::Odt
        && let Some(r#abstract) = &article.r#abstract
        && let Some(Block::Paragraph(paragraph)) = &r#abstract.first()
    {
        meta.insert(
            "abstract".into(),
            inlines_to_meta_inlines(NodeProperty::Content, &paragraph.content, context),
        );
    }

    prepare_comments_for_pandoc(article, context);

    let mut blocks = blocks_to_pandoc(NodeProperty::Content, &article.content, context);

    // The default OpenDocument template writes abstract text outside
    // paragraphs. Use a named section to retain all blocks and formatting.
    if context.format == Format::Odt
        && let Some(content) = &article.r#abstract
        && !content.is_empty()
    {
        let section = pandoc::Block::Div(
            pandoc::Attr {
                identifier: "abstract".into(),
                ..attrs_empty()
            },
            blocks_to_pandoc(NodeProperty::Abstract, content, context),
        );
        blocks.insert(0, section);
    }

    Ok(pandoc::Pandoc { meta, blocks })
}

fn article_from_pandoc(pandoc: pandoc::Pandoc, context: &mut PandocDecodeContext) -> Article {
    let mut title = None;
    let mut date_published = None;
    let mut keywords = None;
    let mut r#abstract = None;

    for (key, value) in pandoc.meta {
        if key == "title" {
            title = Some(inlines_from_meta_inlines(value, context));
        } else if key == "date" {
            date_published = string_from_meta_value(value).parse().ok();
        } else if key == "keywords" {
            if let Some(pandoc::MetaValue::MetaList(meta_keywords)) = Some(value) {
                keywords = Some(
                    meta_keywords
                        .iter()
                        .map(|keyword| string_from_meta_value(keyword.clone()))
                        .collect(),
                );
            }
        } else if key == "abstract" {
            r#abstract = Some(match value {
                pandoc::MetaValue::MetaBlocks(blocks) => blocks_from_pandoc(blocks, context),
                other => vec![Block::Paragraph(Paragraph::new(inlines_from_meta_inlines(
                    other, context,
                )))],
            });
        }
    }

    let mut content = blocks_from_pandoc(pandoc.blocks, context);
    let comments = comments_from_pending(context, &mut content);

    Article {
        title,
        date_published,
        content,
        r#abstract,
        options: Box::new(ArticleOptions {
            keywords,
            comments,
            ..Default::default()
        }),
        ..Default::default()
    }
}
