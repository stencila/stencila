use std::io::{Read, Write};

use indexmap::IndexMap;
use pretty_assertions::assert_eq;
use regex::Regex;
use serde_json::json;
use tempfile::tempdir;
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

use stencila_codec::{
    Codec, EncodeOptions,
    eyre::{Result, bail},
    stencila_schema::{
        Article, ArticleOptions, Block, Inline, Node, Object, Paragraph, Primitive,
        shortcuts::{cb, cc, ce, p, t},
    },
};
use stencila_version::STENCILA_VERSION;

use crate::preprocess::restore_verbatim_char_style;
use crate::{DocxCodec, extract_properties};

fn read_part(path: &std::path::Path, name: &str) -> Result<String> {
    let mut zip = ZipArchive::new(std::fs::File::open(path)?)?;
    let mut xml = String::new();
    zip.by_name(name)?.read_to_string(&mut xml)?;
    Ok(xml)
}

#[tokio::test]
async fn roundtrip_basic() -> Result<()> {
    let article = Node::Article(Article {
        content: vec![
            // Content including nodes that are reconstituted (e.g. code chunk)
            // These paragraphs with code expressions in different positions are regression tests
            p([ce("0", None::<&str>)]),
            p([t("Before "), ce("1 + 2", Some("r"))]),
            p([
                t("Before ]]> & < "),
                ce("3 + 4", Some("python")),
                t(" after."),
            ]),
            cc("plot(data)", Some("r")),
        ],
        options: Box::new(ArticleOptions {
            // Things that are placed in custom properties
            repository: Some("repository".into()),
            path: Some("path".into()),
            commit: Some("1234567".into()),
            extra: Some(Object(IndexMap::from([
                (
                    "generator".into(),
                    Primitive::String(format!("Stencila {STENCILA_VERSION}")),
                ),
                ("boolean".into(), Primitive::Boolean(true)),
                ("integer".into(), Primitive::Integer(123)),
                ("number".into(), Primitive::Number(1.23)),
                ("string".into(), Primitive::String("a string".into())),
                ("identifier".into(), Primitive::String("123".into())),
                ("answer".into(), Primitive::String("true".into())),
                ("literal".into(), Primitive::String("[1, 2]".into())),
                ("array".into(), serde_json::from_value(json!([1, 2, 3]))?),
                (
                    "object".into(),
                    serde_json::from_value(json!({"a": 1, "b": 2}))?,
                ),
            ]))),
            ..Default::default()
        }),
        ..Default::default()
    });

    let temp_dir = tempdir()?;
    let path = temp_dir.path().join("temp.docx");

    DocxCodec
        .to_path(
            &article,
            &path,
            Some(EncodeOptions {
                reproducible: Some(true),
                ..Default::default()
            }),
        )
        .await?;

    let (mut round_tripped, unedited, _) = DocxCodec.from_path(&path, None).await?;
    assert!(unedited.is_some(), "missing unedited snapshot");

    for id in [1, 2] {
        let xml = read_part(&path, &format!("customXml/_rels/item{id}.xml.rels"))?;
        let doc = roxmltree::Document::parse(&xml)?;
        let target = doc
            .root_element()
            .first_element_child()
            .and_then(|rel| rel.attribute("Target"));
        assert_eq!(target, Some(format!("itemProps{id}.xml").as_str()));
    }

    // Strip the encoding options inserted into extra
    if let Node::Article(Article { options, .. }) = &mut round_tripped
        && let Some(extra) = &mut options.extra
    {
        extra.swap_remove("encoding");
    };

    assert_eq!(round_tripped, article);

    Ok(())
}

#[test]
fn word_text_properties_preserve_json_literals() -> Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("properties.docx");
    let mut zip = ZipWriter::new(std::fs::File::create(&path)?);
    zip.start_file("docProps/custom.xml", SimpleFileOptions::default())?;
    zip.write_all(br#"<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/custom-properties"
        xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes">
        <property name="label"><vt:lpwstr>123</vt:lpwstr></property>
        <property name="count"><vt:i4>123</vt:i4></property>
    </Properties>"#)?;
    zip.finish()?;

    let (_, properties) = extract_properties(&path)?;
    assert_eq!(properties["label"], Primitive::String("123".into()));
    assert_eq!(properties["count"], Primitive::Integer(123));
    Ok(())
}

#[tokio::test]
async fn header_image_preserves_jpeg_format() -> Result<()> {
    use tokio::{
        io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
        net::TcpListener,
    };

    let mut output = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(2, 2).write_to(&mut output, image::ImageFormat::Jpeg)?;
    let jpeg = output.into_inner();

    // Serve the logo without a filename extension or Content-Type.
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/logo", listener.local_addr()?);
    let response = jpeg.clone();
    let server = tokio::spawn(async move {
        let (socket, _) = listener.accept().await?;
        let mut reader = BufReader::new(socket);
        let mut line = String::new();
        while reader.read_line(&mut line).await? > 0 && !line.trim().is_empty() {
            line.clear();
        }
        let mut socket = reader.into_inner();
        socket.write_all(b"HTTP/1.0 200 OK\r\n\r\n").await?;
        socket.write_all(&response).await
    });

    let dir = tempdir()?;
    std::fs::write(
        dir.path().join("theme.css"),
        format!(":root {{ --page-top-left-content: url({url}); }}"),
    )?;
    let path = dir.path().join("logo.docx");
    DocxCodec
        .to_path(&Node::Article(Article::default()), &path, None)
        .await?;
    let types = read_part(&path, "[Content_Types].xml")?;
    assert!(types.contains(r#"Extension="jpg" ContentType="image/jpeg""#));
    let mut zip = ZipArchive::new(std::fs::File::open(&path)?)?;
    let mut bytes = Vec::new();
    zip.by_name("word/media/image1.jpg")?
        .read_to_end(&mut bytes)?;
    assert_eq!(bytes, jpeg);
    server.await??;
    Ok(())
}

#[tokio::test]
async fn first_page_only_headers_and_footers_are_linked() -> Result<()> {
    let dir = tempdir()?;
    std::fs::write(
        dir.path().join("theme.css"),
        r#":root {
        --page1-top-left-content: "Cover";
        --page1-bottom-left-content: "Confidential";
    }"#,
    )?;
    let path = dir.path().join("cover.docx");
    let article = Node::Article(Article {
        content: vec![p([t("Cover page")])],
        ..Default::default()
    });
    DocxCodec.to_path(&article, &path, None).await?;
    let document = read_part(&path, "word/document.xml")?;
    assert!(document.contains("<w:titlePg"));
    assert!(document.contains(r#"<w:headerReference w:type="first" r:id="rIdHeader2""#));
    assert!(document.contains(r#"<w:footerReference w:type="first" r:id="rIdFooter2""#));
    assert_eq!(document.matches("<w:headerReference").count(), 1);
    assert_eq!(document.matches("<w:footerReference").count(), 1);
    assert!(read_part(&path, "word/header2.xml")?.contains("Cover"));
    assert!(read_part(&path, "word/footer2.xml")?.contains("Confidential"));
    Ok(())
}

#[tokio::test]
async fn header_and_footer_preserve_text_fonts_and_counters() -> Result<()> {
    let dir = tempdir()?;
    std::fs::write(
        dir.path().join("theme.css"),
        r#":root {
        --page-margin-font-family: "A & B";
        --page-top-left-content: "'Tis the season";
        --page-bottom-left-content: "Notes & credits " counter(page);
        --page-bottom-right-content: counter(page) " / " counter(pages);
    }"#,
    )?;
    let path = dir.path().join("title.docx");
    let article = Node::Article(Article {
        title: Some(vec![t("Research & Development")]),
        content: vec![p([t("Example")])],
        ..Default::default()
    });
    DocxCodec.to_path(&article, &path, None).await?;
    for (part, expected) in [
        (
            "word/header1.xml",
            vec!["'Tis the season", "Research & Development"],
        ),
        (
            "word/footer1.xml",
            vec!["Notes & credits ", "PAGE", "PAGE", " / ", "NUMPAGES"],
        ),
    ] {
        let xml = read_part(&path, part)?;
        let doc = roxmltree::Document::parse(&xml)?;
        assert!(xml.contains(r#"w:ascii="A &amp; B""#));
        let fields = doc
            .descendants()
            .filter(|node| matches!(node.tag_name().name(), "instrText" | "t"))
            .filter_map(|node| node.text())
            .collect::<Vec<_>>();
        assert_eq!(fields, expected, "{part}");
    }
    Ok(())
}

#[tokio::test]
async fn themed_export_preserves_code_and_highlighting_styles() -> Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("code.docx");
    let article = Node::Article(Article {
        content: vec![cb("x = 1", Some("python"))],
        ..Default::default()
    });
    DocxCodec.to_path(&article, &path, None).await?;
    let (Node::Article(decoded), ..) = DocxCodec.from_path(&path, None).await? else {
        bail!("Expected an article");
    };
    let [Block::CodeBlock(block)] = decoded.content.as_slice() else {
        bail!("Expected a code block");
    };
    assert_eq!(block.code.to_string(), "x = 1");

    const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
    let styles = read_part(&path, "word/styles.xml")?;
    let document = read_part(&path, "word/document.xml")?;
    let mut ids = std::collections::HashSet::new();
    let styles = roxmltree::Document::parse(&styles)?;
    for id in styles
        .descendants()
        .filter_map(|node| node.attribute((W, "styleId")))
    {
        assert!(ids.insert(id), "duplicate style {id}");
    }
    for node in roxmltree::Document::parse(&document)?.descendants() {
        if (node.has_tag_name((W, "pStyle")) || node.has_tag_name((W, "rStyle")))
            && let Some(id) = node.attribute((W, "val"))
        {
            assert!(ids.contains(id), "missing style {id}");
        }
    }
    Ok(())
}

#[tokio::test]
async fn save_as_preserves_source_styles_when_available() -> Result<()> {
    let dir = tempdir()?;
    let themed = dir.path().join("themed");
    std::fs::create_dir(&themed)?;
    std::fs::write(
        themed.join("theme.css"),
        r#":root {
        --text-color-primary: #123456;
        --text-font-family: "A & B";
    }"#,
    )?;
    let original = themed.join("original.docx");
    let source = dir.path().join("moved.docx");
    let copy = dir.path().join("copy.docx");
    let article = Node::Article(Article {
        content: vec![p([t("Styled text")])],
        ..Default::default()
    });
    DocxCodec.to_path(&article, &original, None).await?;
    std::fs::rename(original, &source)?;
    let (decoded, ..) = DocxCodec.from_path(&source, None).await?;

    // The caller may not know the original path.
    DocxCodec
        .to_path(&decoded, &dir.path().join("fresh.docx"), None)
        .await?;

    // When the source is available, preserve its styles even outside the workspace.
    let options = EncodeOptions {
        from_path: Some(source),
        ..Default::default()
    };
    DocxCodec.to_path(&decoded, &copy, Some(options)).await?;
    let styles = read_part(&copy, "word/styles.xml")?;
    assert!(styles.contains(r#"w:val="123456""#));
    assert!(styles.contains(r#"w:ascii="A &amp; B""#));
    DocxCodec.to_path(&decoded, &copy, None).await?;
    assert!(read_part(&copy, "word/styles.xml")?.contains(r#"w:val="123456""#));
    Ok(())
}

#[tokio::test]
async fn resave_uses_current_encoding_options() -> Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("resave.docx");
    let options = EncodeOptions {
        template: Some(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/default.docx"),
        ),
        ..Default::default()
    };
    let article = Node::Article(Article {
        content: vec![p([t("Example")])],
        ..Default::default()
    });
    DocxCodec
        .to_path(&article, &path, Some(options.clone()))
        .await?;
    let (decoded, ..) = DocxCodec.from_path(&path, None).await?;
    DocxCodec
        .to_path(
            &decoded,
            &path,
            Some(EncodeOptions {
                render: Some(false),
                ..options
            }),
        )
        .await?;

    let (_, properties) = extract_properties(&path)?;
    let Primitive::Object(encoding) = &properties["encoding"] else {
        bail!("Missing encoding options");
    };
    assert_eq!(encoding["render"], Primitive::Boolean(false));
    let xml = read_part(&path, "docProps/custom.xml")?;
    for name in ["generator", "encoding"] {
        assert_eq!(xml.matches(&format!(r#"name="{name}""#)).count(), 1);
    }
    Ok(())
}

/// Test that preprocessing restores inline code from monospace fonts
///
/// This simulates what happens when a DOCX is edited in Google Docs:
/// 1. Create a DOCX with inline code (which gets VerbatimChar style)
/// 2. Strip the VerbatimChar style (simulating Google Docs)
/// 3. Run preprocessing to restore the style
/// 4. Decode and verify inline code is preserved
#[tokio::test]
async fn preprocessing() -> Result<()> {
    use stencila_codec::stencila_schema::{CodeInline, Text};

    // Create an article with inline code
    let article = Node::Article(Article {
        content: vec![Block::Paragraph(Paragraph {
            content: vec![
                Inline::Text(Text {
                    value: "Some code ".into(),
                    ..Default::default()
                }),
                Inline::CodeInline(CodeInline {
                    code: "1 + 2".into(),
                    ..Default::default()
                }),
                Inline::Text(Text {
                    value: ".".into(),
                    ..Default::default()
                }),
            ],
            ..Default::default()
        })],
        ..Default::default()
    });

    let temp_dir = tempdir()?;
    let original_path = temp_dir.path().join("original.docx");
    let modified_path = temp_dir.path().join("modified.docx");

    // Encode to DOCX
    DocxCodec.to_path(&article, &original_path, None).await?;

    // Read the DOCX, strip VerbatimChar references from document.xml (simulating Google Docs),
    // and write to a new file
    {
        let mut docx = std::fs::File::open(&original_path)?;
        let mut zip = ZipArchive::new(&mut docx)?;

        let mut parts: std::collections::BTreeMap<String, Vec<u8>> =
            std::collections::BTreeMap::new();
        for index in 0..zip.len() {
            let mut file = zip.by_index(index)?;
            let mut buffer = Vec::with_capacity(file.size() as usize);
            file.read_to_end(&mut buffer)?;
            parts.insert(file.name()?.into_owned(), buffer);
        }

        // Strip VerbatimChar style references from document.xml and replace with
        // monospace font (simulating what Google Docs does - it loses the style but
        // preserves the visual appearance as a monospace font)
        if let Some(document_bytes) = parts.get("word/document.xml") {
            let document_str = String::from_utf8(document_bytes.clone())?;
            // Replace the rStyle reference with a monospace font (Roboto Mono - what Google Docs uses)
            let rstyle_regex = Regex::new(r#"<w:rStyle\s+w:val="VerbatimChar"\s*/>"#)?;
            let modified = rstyle_regex
                .replace_all(
                    &document_str,
                    r#"<w:rFonts w:ascii="Roboto Mono" w:hAnsi="Roboto Mono"/>"#,
                )
                .to_string();
            parts.insert("word/document.xml".to_string(), modified.into_bytes());
        }

        // Also remove the VerbatimChar style definition from styles.xml
        // (simulating that Google Docs doesn't preserve custom styles)
        if let Some(styles_bytes) = parts.get("word/styles.xml") {
            let styles_str = String::from_utf8(styles_bytes.clone())?;
            // Remove the entire VerbatimChar style element using a simple replacement
            // (this is a simplified approach - real Google Docs export would just not have the style)
            let style_regex =
                Regex::new(r#"<w:style[^>]*w:styleId="VerbatimChar"[^>]*>.*?</w:style>"#)?;
            let modified = style_regex.replace(&styles_str, "").to_string();
            parts.insert("word/styles.xml".to_string(), modified.into_bytes());
        }

        // Write modified DOCX
        let mut modified_file = std::fs::File::create(&modified_path)?;
        let mut writer = ZipWriter::new(&mut modified_file);
        let opts = SimpleFileOptions::default();

        for (name, data) in parts {
            writer.start_file(name, opts)?;
            writer.write_all(&data)?;
        }
        writer.finish()?;
    }

    // Without preprocessing, the inline code would be lost
    let (decoded_without_preprocess, ..) = DocxCodec.from_path(&modified_path, None).await?;
    if let Node::Article(Article { content, .. }) = &decoded_without_preprocess
        && let Some(block) = content.first()
        && let stencila_codec::stencila_schema::Block::Paragraph(para) = block
    {
        // Without preprocessing, there should be no CodeInline
        let has_code_inline = para
            .content
            .iter()
            .any(|inline| matches!(inline, Inline::CodeInline(_)));
        assert!(
            !has_code_inline,
            "Without preprocessing, inline code should be lost"
        );
    }

    // Now apply preprocessing
    restore_verbatim_char_style(&modified_path)?;

    // After preprocessing, the inline code should be restored
    let (decoded_with_preprocess, ..) = DocxCodec.from_path(&modified_path, None).await?;
    if let Node::Article(Article { content, .. }) = &decoded_with_preprocess
        && let Some(block) = content.first()
        && let stencila_codec::stencila_schema::Block::Paragraph(para) = block
    {
        // With preprocessing, there should be a CodeInline
        let Some(code_inline) = para.content.iter().find_map(|inline| {
            if let Inline::CodeInline(ci) = inline {
                Some(ci)
            } else {
                None
            }
        }) else {
            bail!("With preprocessing, inline code should be restored");
        };

        assert_eq!(code_inline.code.to_string(), "1 + 2");
    }

    Ok(())
}
