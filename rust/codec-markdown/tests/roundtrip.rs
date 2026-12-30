use stencila_codec::{
    DecodeOptions, EncodeOptions, NodeType,
    eyre::{Result, bail, eyre},
    stencila_format::Format,
    stencila_schema::{Article, Block, Inline, Node},
};
use stencila_codec_markdown::{decode, encode};

fn article(source: &str, format: Format) -> Result<Article> {
    let (Node::Article(article), _) = decode(
        source,
        Some(DecodeOptions {
            format: Some(format),
            ..Default::default()
        }),
    )?
    else {
        bail!("expected Article")
    };
    Ok(article)
}

fn paragraph(source: &str, format: Format) -> Result<Vec<Inline>> {
    let article = article(source, format)?;
    let Some(Block::Paragraph(p)) = article.content.into_iter().next() else {
        bail!("expected paragraph")
    };
    Ok(p.content)
}

#[test]
fn forward_references() -> Result<()> {
    let source = "[**Docs**][REF] ![plot][] [ref]\n\n[ref]: /docs \"Title\"\n[plot]: plot.png\n[ref]: /ignored";
    let content = paragraph(source, Format::Markdown)?;
    let [
        Inline::Link(link),
        _,
        Inline::ImageObject(image),
        _,
        Inline::Link(shortcut),
    ] = content.as_slice()
    else {
        bail!("expected links and image")
    };
    assert_eq!(link.target, "/docs");
    assert_eq!(link.title.as_deref(), Some("Title"));
    assert!(matches!(link.content.as_slice(), [Inline::Strong(_)]));
    assert_eq!(image.content_url, "plot.png");
    assert_eq!(shortcut.target, "/docs");
    Ok(())
}

#[test]
fn hard_and_soft_breaks() -> Result<()> {
    let source = "One  \ntwo\\\nthree\nfour";
    let article = article(source, Format::Markdown)?;
    let (encoded, _) = encode(&Node::Article(article), None)?;
    for md in [source, &encoded] {
        let content = paragraph(md, Format::Markdown)?;
        assert!(
            matches!(content.as_slice(), [Inline::Text(t)] if t.value == "One\ntwo\nthree four")
        );
    }
    Ok(())
}

#[test]
fn repeated_footnotes() -> Result<()> {
    let content = paragraph("A[^a] B[^a]\n\n[^a]: note", Format::Markdown)?;
    let [_, Inline::Note(first), _, Inline::Note(second)] = content.as_slice() else {
        bail!("expected two footnotes")
    };
    assert!(!first.content.is_empty());
    assert_eq!(first.content, second.content);
    assert_ne!(first.content[0].node_id(), second.content[0].node_id());
    Ok(())
}

#[test]
fn mixed_extensions() -> Result<()> {
    for (source, format) in [
        ("`x`{python exec} H~2~O @smith {{ y }}", Format::Smd),
        ("H~2~O @smith {{ y }} {eval}`x`", Format::Myst),
    ] {
        let content = paragraph(source, format)?;
        assert!(content.iter().any(|i| matches!(i, Inline::Citation(_))));
        assert!(content.iter().any(|i| matches!(i, Inline::Subscript(_))));
        assert_eq!(
            content
                .iter()
                .filter(|i| matches!(i, Inline::CodeExpression(_)))
                .count(),
            2
        );
    }
    Ok(())
}

#[test]
fn quarto_options_are_emitted_once() -> Result<()> {
    for (key, lang, prefix) in [("fig-cap", "python", "#|"), ("tbl-cap", "js", "//|")] {
        let mut md = format!(
            "```{{{lang}}}\n{prefix} label: abc\n{prefix} echo: false\n{prefix} {key}: Title\nx = 1\n{prefix} label: literal\n```"
        );
        for _ in 0..2 {
            let article = article(&md, Format::Qmd)?;
            assert!(
                matches!(article.content.as_slice(), [Block::CodeChunk(c)] if c.code == format!("{prefix} echo: false\nx = 1\n{prefix} label: literal"))
            );
            (md, _) = encode(
                &Node::Article(article),
                Some(EncodeOptions {
                    format: Some(Format::Qmd),
                    ..Default::default()
                }),
            )?;
            assert_eq!(md.matches("label: abc").count(), 1);
            assert_eq!(md.matches(key).count(), 1);
            assert!(md.contains(&format!("Title\"\n{prefix} echo: false")));
        }
    }
    Ok(())
}

#[test]
fn out_of_order_replies() -> Result<()> {
    let source = "[>>c]: root\n\n[>>b]{parent=\"a\"}: second\n\n[>>a]{parent=\"c\"}: first";
    let article = article(source, Format::Smd)?;
    let (md, _) = encode(&Node::Article(article), None)?;
    assert!(md.contains("[>>b]{parent=\"a\"}: second"));
    Ok(())
}

#[test]
fn source_ranges() -> Result<()> {
    for (source, format, kind, expected) in [
        (
            "Before\n\n:::{note}\nhello\n:::\n",
            Format::Myst,
            NodeType::Admonition,
            ":::{note}\nhello\n:::",
        ),
        (
            "Before\n\n<div>hello</div>\n",
            Format::Markdown,
            NodeType::RawBlock,
            "<div>hello</div>",
        ),
        (
            "abc \\(x\\) xyz",
            Format::Markdown,
            NodeType::MathInline,
            "\\(x\\)",
        ),
        (
            "Before\r\n\r\n# Heading\r\n",
            Format::Markdown,
            NodeType::Heading,
            "# Heading",
        ),
        (
            "👋 **bold**\n",
            Format::Markdown,
            NodeType::Strong,
            "**bold**",
        ),
        (
            "::: section\n# Heading\n:::\n",
            Format::Smd,
            NodeType::Heading,
            "# Heading",
        ),
        (
            "[>>c]: text\n\n# Heading",
            Format::Smd,
            NodeType::Heading,
            "# Heading",
        ),
        (
            "👋 `x`{python exec} @smith",
            Format::Smd,
            NodeType::CodeExpression,
            "`x`{python exec}",
        ),
        (
            "👋 `x`{python exec} @smith",
            Format::Smd,
            NodeType::Citation,
            "@smith",
        ),
        (
            "👋 {eval}`x`",
            Format::Myst,
            NodeType::CodeExpression,
            "{eval}`x`",
        ),
        (
            ":::{note}\nhello\n:::\n\n# Heading",
            Format::Myst,
            NodeType::Heading,
            "# Heading",
        ),
    ] {
        let (_, info) = decode(
            source,
            Some(DecodeOptions {
                format: Some(format),
                ..Default::default()
            }),
        )?;
        let range = &info
            .mapping
            .entries()
            .iter()
            .find(|e| e.node_type == kind)
            .ok_or_else(|| eyre!("missing {kind}"))?
            .range;
        let start = source
            .split_once(expected)
            .ok_or_else(|| eyre!("expected substring"))?
            .0
            .chars()
            .count();
        assert_eq!(*range, start..start + expected.chars().count(), "{source}");
    }
    Ok(())
}

#[test]
fn shared_options_report_losses_on_the_owning_node() -> Result<()> {
    use serde_json::json;
    use stencila_codec_markdown_trait::{MarkdownCodec, MarkdownEncodeContext};

    for (input, expected) in [
        (
            json!({"type":"CallArgument","name":"x","code":"42","executionCount":2}),
            "CallArgument.executionCount",
        ),
        (
            json!({"type":"CallBlock","source":"demo.smd","arguments":[],"executionCount":3}),
            "CallBlock.executionCount",
        ),
        (
            json!({"type":"IncludeBlock","source":"demo.smd","executionCount":3}),
            "IncludeBlock.executionCount",
        ),
        (
            json!({"type":"MathInline","code":"x","mathml":"<math/>"}),
            "MathInline.mathml",
        ),
        (
            json!({"type":"StyledBlock","code":"x","content":[],"css":"p {}"}),
            "StyledBlock.css",
        ),
    ] {
        let node: Node = serde_json::from_value(input)?;
        let mut context = MarkdownEncodeContext::new(None, None);
        node.to_markdown(&mut context);
        assert_eq!(
            serde_json::to_value(context.losses)?,
            json!({(expected): 1})
        );
    }
    Ok(())
}
