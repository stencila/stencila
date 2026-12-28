use std::{fs, path::Path};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use stencila_codec::{
    Codec, DecodeOptions, EncodeOptions,
    eyre::{Result, bail},
    stencila_schema::{
        Article, Block, Node, RawBlock,
        shortcuts::{img, p, t},
    },
};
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
