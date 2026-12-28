use std::{fs, path::Path};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use stencila_codec::{
    Codec, DecodeOptions, EncodeOptions,
    eyre::{Result, bail},
    stencila_schema::{
        Article, Author, Block, Citation, CitationGroup, CodeChunk, ImageObject, Inline, Node,
        RawBlock, Reference, Section, SectionType,
        shortcuts::{cc, ce, ct, ctg, em, h1, img, p, t},
    },
};
use stencila_codec_json::JsonCodec;
use stencila_codec_odt::OdtCodec;
use tempfile::tempdir;

const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAABAAAAAMCAIAAADkharWAAAAF0lEQVR4nGNkYPjPQApgIkn1qIYRpAEAZLEBF1xzSw4AAAAASUVORK5CYII=";

fn article(content: Vec<Block>) -> Node {
    Node::Article(Article {
        content,
        ..Default::default()
    })
}

async fn decode(path: &Path) -> Result<Article> {
    let (Node::Article(article), ..) = OdtCodec.from_path(path, None).await? else {
        bail!("Expected an article");
    };
    Ok(article)
}

#[tokio::test]
async fn embedded_images_survive_resave() -> Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("images.odt");
    let uri = format!("data:image/png;base64,{PNG}");
    let original = article(vec![p([img(&uri)]), p([t("Inline "), img(&uri)])]);
    OdtCodec.to_path(&original, &path, None).await?;
    let decoded = decode(&path).await?;
    let [Block::ImageObject(image), Block::Paragraph(paragraph)] = decoded.content.as_slice()
    else {
        bail!("Expected block and inline images");
    };
    assert_eq!(image.content_url, uri);
    assert_eq!(paragraph.content.last(), Some(&img(&uri)));
    OdtCodec
        .to_path(&Node::Article(decoded), &path, None)
        .await?;
    assert_eq!(decode(&path).await?.content.len(), 2);

    let extracted = dir.path().join("extracted");
    let (Node::Article(article), ..) = OdtCodec
        .from_path(
            &path,
            Some(DecodeOptions {
                tool_args: vec![format!("--extract-media={}", extracted.display())],
                ..Default::default()
            }),
        )
        .await?
    else {
        bail!("Expected an article")
    };
    let Some(Block::ImageObject(image)) = article.content.first() else {
        bail!("Missing extracted image")
    };
    assert!(Path::new(&image.content_url).starts_with(&extracted));
    assert_eq!(fs::read(&image.content_url)?, STANDARD.decode(PNG)?);
    Ok(())
}

#[tokio::test]
async fn resources_resolve_from_source_unless_overridden() -> Result<()> {
    let dir = tempdir()?;
    let assets = dir.path().join("figures");
    fs::create_dir(&assets)?;
    fs::write(assets.join("plot.png"), STANDARD.decode(PNG)?)?;
    let node = article(vec![p([img("plot.png")])]);
    let path = dir.path().join("plots.odt");
    for (from_path, tool_args) in [
        (assets.join("article.smd"), vec![]),
        (
            dir.path().join("article.smd"),
            vec!["--resource-path".into(), assets.display().to_string()],
        ),
    ] {
        OdtCodec
            .to_path(
                &node,
                &path,
                Some(EncodeOptions {
                    from_path: Some(from_path),
                    tool_args,
                    ..Default::default()
                }),
            )
            .await?;
        let decoded = decode(&path).await?;
        let [Block::ImageObject(image)] = decoded.content.as_slice() else {
            bail!("Expected the relative image to be packaged");
        };
        assert_eq!(image.content_url, format!("data:image/png;base64,{PNG}"));
    }
    Ok(())
}

#[tokio::test]
async fn coarse_latex_preserves_content_in_both_render_modes() -> Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("latex.odt");
    let node = article(vec![Block::RawBlock(RawBlock::new(
        "latex".into(),
        r"\section{Introduction} Article body.".into(),
    ))]);
    for render in [false, true] {
        OdtCodec
            .to_path(
                &node,
                &path,
                Some(EncodeOptions {
                    render: Some(render),
                    ..Default::default()
                }),
            )
            .await?;
        assert!(
            decode(&path)
                .await?
                .content
                .contains(&p([t("Article body.")]))
        );
    }
    Ok(())
}

#[tokio::test]
async fn missing_image_is_reported() -> Result<()> {
    let dir = tempdir()?;
    let node = article(vec![p([img(dir
        .path()
        .join("missing.png")
        .display()
        .to_string())])]);
    let info = OdtCodec
        .to_path(&node, &dir.path().join("missing.odt"), None)
        .await?;
    assert!(
        info.losses
            .iter()
            .any(|(key, count)| key == "ImageObject.contentUrl" && count == 1)
    );
    Ok(())
}

#[tokio::test]
async fn literal_appendix_headings_survive_roundtrip() -> Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("appendices.odt");
    let headings = ["Appendix", "Appendix A", "Appendix Examples"].map(|text| h1([t(text)]));
    OdtCodec
        .to_path(&article(headings.to_vec()), &path, None)
        .await?;
    assert_eq!(decode(&path).await?.content, headings);
    Ok(())
}

#[tokio::test]
async fn source_mode_falls_back_to_static_code() -> Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("source.odt");
    let node = article(vec![
        p([t("Answer "), ce("6 * 7", Some("python"))]),
        cc("print(123)", Some("python")),
    ]);
    let info = OdtCodec
        .to_path(
            &node,
            &path,
            Some(EncodeOptions {
                render: Some(false),
                ..Default::default()
            }),
        )
        .await?;
    let decoded = decode(&path).await?;
    let [Block::Paragraph(para), Block::CodeBlock(chunk)] = decoded.content.as_slice() else {
        bail!("Missing static code block");
    };
    let Some(Inline::CodeInline(expr)) = para.content.last() else {
        bail!("Missing inline code");
    };
    assert_eq!(expr.code.as_str(), "6 * 7");
    assert_eq!(chunk.code.as_str(), "print(123)");
    for kind in ["CodeChunk", "CodeExpression"] {
        assert!(info.losses.iter().any(|(key, _)| key == kind));
    }
    Ok(())
}

#[tokio::test]
async fn multiple_outputs_render_in_order_and_restore_one_chunk() -> Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("plots.odt");
    let cache = dir.path().join("cache.json");
    let first = format!("data:image/png;base64,{PNG}");
    let last = "data:image/gif;base64,R0lGODdhCAAIAIEAAP8AAAAAAAAAAAAAACwAAAAACAAIAAAIDwABCBxIsKDBgwgTKkwYEAA7";
    let chunk = Block::CodeChunk(CodeChunk {
        code: "plots()".into(),
        outputs: Some(vec![
            Node::ImageObject(ImageObject::new(first.clone())),
            Node::String("Result".into()),
            Node::ImageObject(ImageObject::new(last.into())),
        ]),
        ..Default::default()
    });
    let node = article(vec![chunk.clone()]);
    OdtCodec.to_path(&node, &path, None).await?;
    let decoded = decode(&path).await?;
    let [
        Block::ImageObject(a),
        Block::Paragraph(label),
        Block::ImageObject(b),
    ] = decoded.content.as_slice()
    else {
        bail!("Expected both plots with the label in between");
    };
    assert_eq!(a.content_url, first);
    assert_eq!(label.content, [t("Result")]);
    assert_eq!(b.content_url, last);

    JsonCodec.to_path(&node, &cache, None).await?;
    OdtCodec
        .to_path(
            &node,
            &path,
            Some(EncodeOptions {
                reproducible: Some(true),
                ..Default::default()
            }),
        )
        .await?;
    let (Node::Article(restored), ..) = OdtCodec
        .from_path(
            &path,
            Some(DecodeOptions {
                cache: Some(cache),
                ..Default::default()
            }),
        )
        .await?
    else {
        bail!("Expected an article")
    };
    assert_eq!(restored.content, [chunk]);
    Ok(())
}

#[tokio::test]
async fn citations_keep_their_rendering_or_show_their_targets() -> Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("citations.odt");
    let mut citation = Citation::new("smith".into());
    citation.options.content = Some(vec![em([t("Smith")])]);
    let mut group = CitationGroup::new(vec![citation.clone(), Citation::new("jones".into())]);
    group.content = Some(vec![t("(Smith and Jones)")]);
    let mut page = Citation::new("jones".into());
    page.options.citation_prefix = Some("see ".into());
    page.options.citation_suffix = Some(", p. 5".into());
    let node = article(vec![
        p([
            Inline::Citation(citation),
            t(" and "),
            Inline::CitationGroup(group),
        ]),
        p([ct("smith"), t(" and "), ctg(["smith", "jones"])]),
        p([Inline::Citation(page)]),
    ]);
    let info = OdtCodec.to_path(&node, &path, None).await?;
    assert_eq!(
        decode(&path).await?.content,
        [
            p([em([t("Smith")]), t(" and (Smith and Jones)")]),
            p([t("[smith] and [smith; jones]")]),
            p([t("[see jones, p. 5]")]),
        ]
    );
    for kind in ["Citation", "CitationGroup"] {
        assert!(info.losses.iter().any(|(key, _)| key == kind));
    }
    Ok(())
}

#[tokio::test]
async fn references_render_once_at_the_requested_position() -> Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("references.odt");
    let mut rendered = Reference::default();
    rendered.options.content = Some(vec![em([t("Rendered entry")])]);
    let references = vec![
        Reference {
            id: Some("ref1".into()),
            title: Some(vec![t("Sample publication")]),
            ..Default::default()
        },
        rendered,
    ];
    let body = || p([t("Body")]);
    let heading = || h1([t("References")]);
    let manual = || p([t("Manual entry")]);
    let formatted = || p([em([t("Rendered entry")])]);
    let fallback = || p([t("[ref1] Sample publication.")]);
    let section = |content| {
        Block::Section(Section {
            section_type: Some(SectionType::References),
            content,
            ..Default::default()
        })
    };
    for (content, expected) in [
        (
            vec![body()],
            vec![body(), heading(), fallback(), formatted()],
        ),
        (
            vec![section(vec![]), body()],
            vec![heading(), fallback(), formatted(), body()],
        ),
        (
            vec![section(vec![heading(), manual(), formatted()])],
            vec![heading(), manual(), formatted(), fallback()],
        ),
    ] {
        let node = Node::Article(Article {
            content,
            references: Some(references.clone()),
            ..Default::default()
        });
        let info = OdtCodec.to_path(&node, &path, None).await?;
        assert_eq!(decode(&path).await?.content, expected);
        assert!(
            info.losses
                .iter()
                .any(|(key, _)| key == "Article.references")
        );
    }
    Ok(())
}

#[tokio::test]
async fn front_matter_survives_resave_without_duplicating_body_text() -> Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("metadata.odt");
    let mut original = Article {
        title: Some(vec![t("An "), em([t("important")]), t(" study")]),
        authors: Some(vec!["Jane Doe".parse()?, "Sam White".parse()?]),
        date_published: Some("2025-04-07".parse()?),
        r#abstract: Some(vec![
            p([t("First paragraph")]),
            p([em([t("Second paragraph")])]),
        ]),
        content: vec![p([t("Jane Doe")]), p([t("Body")])],
        ..Default::default()
    };
    original.options.keywords = Some(vec!["one".into(), "two".into()]);
    let mut node = Node::Article(original.clone());
    for _ in 0..2 {
        OdtCodec.to_path(&node, &path, None).await?;
        let decoded = decode(&path).await?;
        assert_eq!(decoded.title, original.title);
        assert_eq!(
            decoded
                .authors
                .iter()
                .flatten()
                .map(Author::name)
                .collect::<Vec<_>>(),
            ["Jane Doe", "Sam White"]
        );
        assert_eq!(decoded.date_published, original.date_published);
        assert_eq!(decoded.options.keywords, original.options.keywords);
        assert_eq!(decoded.r#abstract, original.r#abstract);
        assert_eq!(decoded.content, original.content);
        node = Node::Article(decoded);
    }
    Ok(())
}

#[tokio::test]
async fn document_properties_fill_blank_front_matter() -> Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("properties.odt");
    let template = dir.path().join("custom.opendocument");
    fs::write(
        &template,
        r#"<office:document-content
        xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
        xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0">
        <office:body><office:text>
            <text:p text:style-name="Title"/>
            $body$
        </office:text></office:body>
    </office:document-content>"#,
    )?;
    let original = Article {
        title: Some(vec![t("Example")]),
        authors: Some(vec!["Jane Doe".parse()?, "Sam White".parse()?]),
        content: vec![p([t("Example")])],
        ..Default::default()
    };
    OdtCodec
        .to_path(
            &Node::Article(original.clone()),
            &path,
            Some(EncodeOptions {
                tool_args: vec![format!("--template={}", template.display())],
                ..Default::default()
            }),
        )
        .await?;
    let decoded = decode(&path).await?;
    assert_eq!(decoded.title, original.title);
    assert_eq!(decoded.authors, original.authors);
    assert_eq!(decoded.content, original.content);
    assert!(decoded.date_published.is_none());
    Ok(())
}
