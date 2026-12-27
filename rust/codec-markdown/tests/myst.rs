use stencila_codec::{
    DecodeOptions, EncodeOptions,
    eyre::{Result, bail},
    stencila_format::Format,
    stencila_schema::{AdmonitionType, Block, Inline, Node},
};
use stencila_codec_markdown::{decode, encode};

/// Check the initial parse and the parse after the MyST encoder normalizes the fences.
fn check_roundtrip(source: &str, check: impl Fn(&[Block]) -> Result<()>) -> Result<()> {
    let parse = |md: &str| -> Result<Node> {
        let (node, info) = decode(
            md,
            Some(DecodeOptions {
                format: Some(Format::Myst),
                strict: Some(true),
                ..Default::default()
            }),
        )?;
        let Node::Article(article) = &node else {
            bail!("expected article for {md}, got {}", info.messages)
        };
        check(&article.content)?;
        Ok(node)
    };
    let node = parse(source)?;
    let (encoded, _) = encode(
        &node,
        Some(EncodeOptions {
            format: Some(Format::Myst),
            ..Default::default()
        }),
    )?;
    parse(&encoded)?;
    Ok(())
}

#[test]
fn nested_directives() -> Result<()> {
    for (outer, inner) in [("::::", ":::"), (":::", ":::::"), (":::", ":::")] {
        let source = format!(
            "{outer}{{note}}\n{inner}{{tip}}\n:class: dropdown\n\nhello\n{inner}\n\nAfter tip\n{outer}\n\n# After note"
        );
        check_roundtrip(&source, |blocks| {
            let [Block::Admonition(note), Block::Heading(_)] = blocks else {
                bail!("expected only the note and heading")
            };
            assert_eq!(note.admonition_type, AdmonitionType::Note);
            assert_eq!(note.is_folded, None);
            let [Block::Admonition(tip), Block::Paragraph(_)] = note.content.as_slice() else {
                bail!("expected tip followed by a paragraph")
            };
            assert_eq!(tip.admonition_type, AdmonitionType::Tip);
            assert_eq!(tip.is_folded, Some(true));
            assert!(matches!(tip.content.as_slice(), [Block::Paragraph(_)]));
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn consecutive_panel_targets() -> Result<()> {
    check_roundtrip(
        "::::{figure}\n(a)=\n![A](a.png)\n(b)=\n![B](b.png)\n\nCaption\n::::",
        |blocks| {
            let [Block::Figure(figure)] = blocks else {
                bail!("expected composite figure")
            };
            assert_eq!(figure.content.len(), 2);
            for (block, label) in figure.content.iter().zip(["a", "b"]) {
                let Block::Figure(panel) = block else {
                    bail!("expected panel")
                };
                assert_eq!(panel.label.as_deref(), Some(label));
                assert!(
                    matches!(panel.content.as_slice(), [Block::ImageObject(image)] if image.content_url == format!("{label}.png"))
                );
            }
            assert!(
                matches!(figure.caption.as_deref(), Some([Block::Paragraph(p)]) if matches!(p.content.as_slice(), [Inline::Text(t)] if t.value.string == "Caption"))
            );
            Ok(())
        },
    )
}

#[test]
fn literal_fences_inside_directives() -> Result<()> {
    let source = "::::{note}\n\n````text\n:::{tip}\n:class: dropdown\n```\n:::\n````\n\n::::";
    check_roundtrip(source, |blocks| {
        let [Block::Admonition(note)] = blocks else {
            bail!("expected a single note");
        };
        assert_eq!(note.is_folded, None);
        let [Block::CodeBlock(code)] = note.content.as_slice() else {
            bail!("expected a literal code block");
        };
        assert_eq!(code.code.string, ":::{tip}\n:class: dropdown\n```\n:::");
        Ok(())
    })
}
