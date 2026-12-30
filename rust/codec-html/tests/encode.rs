use stencila_codec::{
    Codec, EncodeOptions,
    eyre::Result,
    stencila_schema::shortcuts::{art, cb, p, sup, t},
};
use stencila_codec_html::HtmlCodec;

#[tokio::test]
async fn indentation_preserves_preformatted_text_and_adjacent_inlines() -> Result<()> {
    let node = art([
        p([t("e"), sup([t("2")]), t("x")]),
        cb("    x = 1\n", None::<String>),
    ]);
    let (html, _) = HtmlCodec
        .to_string(
            &node,
            Some(EncodeOptions {
                compact: Some(false),
                ..Default::default()
            }),
        )
        .await?;

    assert_eq!(
        html,
        "<article>\n  <p><span>e</span><sup><span>2</span></sup><span>x</span></p>\n  <pre>    x = 1\n</pre>\n</article>"
    );
    Ok(())
}

#[tokio::test]
async fn standalone_uses_escaped_article_metadata() -> Result<()> {
    use stencila_codec::stencila_schema::{Article, Node, Object, Primitive, shortcuts::em};

    let mut article = Article {
        title: Some(vec![t("A & "), em([t("<B>")])]),
        ..Default::default()
    };
    article.options.extra = Some(Object::from([("lang", Primitive::String("mi-NZ".into()))]));
    let (html, _) = HtmlCodec
        .to_string(
            &Node::Article(article),
            Some(EncodeOptions {
                standalone: Some(true),
                ..Default::default()
            }),
        )
        .await?;

    assert!(html.contains(r#"<html lang="mi-NZ">"#), "{html}");
    assert!(html.contains("<title>A &amp; &lt;B&gt;</title>"), "{html}");
    Ok(())
}

#[tokio::test]
async fn standalone_does_not_assign_a_language_or_emit_an_empty_title() -> Result<()> {
    use stencila_codec::stencila_schema::{Article, Node};
    let article = Node::Article(Article {
        title: Some(vec![]),
        ..Default::default()
    });
    let (html, _) = HtmlCodec
        .to_string(
            &article,
            Some(EncodeOptions {
                standalone: Some(true),
                compact: Some(false),
                ..Default::default()
            }),
        )
        .await?;
    assert!(html.contains("<html>"), "{html}");
    assert!(html.contains("<title>Untitled</title>"), "{html}");
    Ok(())
}

async fn check_round_trip(source: &str, check: impl Fn(&str)) -> Result<()> {
    use stencila_codec_html::decode;
    let (original, imported) = decode(source, None)?;
    assert!(
        imported.losses.is_empty(),
        "{source}: {:?}",
        imported.losses.iter().collect::<Vec<_>>()
    );
    for compact in [true, false] {
        let (html, info) = HtmlCodec
            .to_string(
                &original,
                Some(EncodeOptions {
                    compact: Some(compact),
                    ..Default::default()
                }),
            )
            .await?;
        check(&html);
        assert!(info.losses.is_empty());
        let (round_trip, decoded) = decode(&html, None)?;
        assert_eq!(original, round_trip, "{html}");
        assert!(
            decoded.losses.is_empty(),
            "{html}: {:?}",
            decoded.losses.iter().collect::<Vec<_>>()
        );
    }
    Ok(())
}

#[tokio::test]
async fn table_cells_captions_and_row_groups_survive_export() -> Result<()> {
    let source = r#"<table id="values">
        <caption>Values</caption>
        <thead><tr><th colspan="2">Header</th></tr></thead>
        <tbody><tr id="pair"><td>A</td><td>B</td></tr></tbody>
        <tfoot><tr><td>End</td></tr></tfoot>
    </table>"#;
    check_round_trip(source, |html| {
        assert!(
            html.contains("<caption>") && html.contains("<thead>") && html.contains("<tfoot>"),
            "{html}"
        );
        assert!(
            html.contains("<th colspan='2'>") && html.contains("<td>"),
            "{html}"
        );
    })
    .await
}

#[tokio::test]
async fn figure_caption_and_image_id_survive_export() -> Result<()> {
    let source = r#"<figure id="fig">
        <img id="plot" src="data.png" alt="A &amp; B">
        <figcaption>Plot <em>one</em>.</figcaption>
    </figure>"#;
    check_round_trip(source, |html| {
        assert!(
            html.contains("<figcaption") && html.contains("id='plot'"),
            "{html}"
        );
    })
    .await
}

#[tokio::test]
async fn text_and_attribute_entities_are_escaped_once() -> Result<()> {
    let source = r#"<p>A &amp; B <a href="?x=1&amp;y=2" title="&quot;quoted&quot;">a &lt; b</a>
        <img src="a.png" alt="" title="'quote'"></p>"#;
    check_round_trip(source, |html| {
        assert!(html.contains("alt=''"), "{html}");
        assert!(!html.contains("&amp;amp;"), "{html}");
    })
    .await
}

#[tokio::test]
async fn line_breaks_survive_without_changing_code() -> Result<()> {
    check_round_trip(
        "<p>Line one<br>Line two<br><br>End</p><pre>Line one\nLine two</pre>",
        |html| {
            assert_eq!(html.matches("<br").count(), 3, "{html}");
            assert!(html.contains("<pre>Line one\nLine two</pre>"), "{html}");
        },
    )
    .await
}

#[tokio::test]
async fn inline_css_and_classes_survive_together() -> Result<()> {
    let source = r#"<div class="box" style="color: red">
        <p><span class="lead featured" style="font-family: 'A &amp; B'">Text</span></p>
    </div>"#;
    check_round_trip(source, |html| {
        assert!(
            html.contains("class='box'") && html.contains("style='color: red'"),
            "{html}"
        );
        assert!(
            html.contains("class='lead featured'") && html.contains("style='font-family:"),
            "{html}"
        );
    })
    .await
}

#[tokio::test]
async fn internal_targets_survive_on_containers_and_formatted_text() -> Result<()> {
    let source = r##"<section id="intro">
        <p><a href="#points">Points</a></p>
        <ol id="points"><li id="first">The <b id="goal">goal</b></li></ol>
    </section>"##;
    check_round_trip(source, |html| {
        for id in ["intro", "points", "first", "goal"] {
            assert!(html.contains(&format!("id='{id}'")), "{html}");
        }
    })
    .await
}

#[tokio::test]
async fn reports_loss_when_heading_level_is_outside_html_range() -> Result<()> {
    use stencila_codec::stencila_schema::shortcuts::h;
    let article = art([h(9, [t("Deep heading")])]);
    let (html, info) = HtmlCodec.to_string(&article, None).await?;
    assert!(html.contains("<h6>"), "{html}");
    assert_eq!(
        info.losses.iter().collect::<Vec<_>>(),
        [("Heading.level", 1)]
    );
    Ok(())
}

#[tokio::test]
async fn list_direction_and_void_elements_use_html_markup() -> Result<()> {
    check_round_trip(
        r##"<ol reversed><li>Two</li><li>One</li></ol><hr><p><img src="a.png"></p>"##,
        |html| {
            assert!(html.contains("<ol reversed"), "{html}");
            assert!(
                !html.contains("</img>") && !html.contains("</hr>"),
                "{html}"
            );
        },
    )
    .await
}

#[tokio::test]
async fn body_id_remains_an_internal_link_target() -> Result<()> {
    check_round_trip(
        r##"<body id="start"><p><a href="#start">Back</a></p></body>"##,
        |html| {
            assert!(
                html.contains("id='start'") && html.contains("href='#start'"),
                "{html}"
            );
        },
    )
    .await
}

#[tokio::test]
async fn reports_flattened_image_formatting_and_omitted_metadata() -> Result<()> {
    use stencila_codec::stencila_schema::{ImageObject, Inline, shortcuts::em};

    let mut image = ImageObject {
        content_url: "plot.png".into(),
        caption: Some(vec![em([t("Results")])]),
        media_type: Some("image/png".into()),
        ..Default::default()
    };
    image.options.description = Some("Study results".into());
    let node = art([p([Inline::ImageObject(image)])]);
    let (html, info) = HtmlCodec.to_string(&node, None).await?;
    assert!(html.contains("alt='Results'"), "{html}");
    assert_eq!(
        info.losses.iter().collect::<Vec<_>>(),
        [
            ("ImageObject.caption", 1),
            ("ImageObject.description", 1),
            ("ImageObject.mediaType", 1)
        ]
    );
    Ok(())
}

#[test]
fn generated_attributes_distinguish_empty_absent_and_nested_strings() {
    use stencila_codec::stencila_schema::{Article, Link};
    use stencila_codec_html_trait::to_html;

    let link = Link {
        target: "a'b&c".into(),
        title: Some(String::new()),
        jats_ref_type: Some("fig".into()),
        ..Default::default()
    };
    assert_eq!(
        to_html(&link).0,
        "<a href='a&#x27;b&amp;c' title='' data-jats-ref-type='fig'></a>"
    );

    let mut article = Article::default();
    article.options.alternate_names = Some(vec!["A&B".into(), "C".into()]);
    assert_eq!(
        to_html(&article).0,
        r#"<article alternate-names='["A&amp;B","C"]'></article>"#
    );
}

#[test]
fn slots_omit_empty_content_and_follow_flattened_attributes() {
    use stencila_codec::stencila_schema::Figure;
    use stencila_codec_html_trait::to_html;

    let mut figure = Figure {
        caption: Some(vec![]),
        content: vec![p([t("Body")])],
        ..Default::default()
    };
    figure.options.name = Some("A&B".into());
    assert_eq!(
        to_html(&figure).0,
        "<figure name='A&amp;B'><p><span>Body</span></p></figure>"
    );
    figure.caption = Some(vec![p([t("Caption")])]);
    assert_eq!(
        to_html(&figure).0,
        "<figure name='A&amp;B'><figcaption slot='caption'><p><span>Caption</span></p></figcaption><p><span>Body</span></p></figure>"
    );
}

#[test]
fn numeric_union_attributes_keep_display_spelling() {
    use stencila_codec::stencila_schema::{Article, DatatableColumn, Primitive, StringOrNumber};
    use stencila_codec_html_trait::to_html;

    let mut article = Article::default();
    article.options.version = Some(StringOrNumber::Number(1.0));
    assert_eq!(to_html(&article).0, "<article version='1'></article>");
    let column = DatatableColumn::new(
        "x".into(),
        vec![Primitive::Number(1.0), Primitive::String("1".into())],
    );
    assert_eq!(
        to_html(&column).0,
        r#"<stencila-datatable-column name='x' values='[1,"1"]'></stencila-datatable-column>"#
    );
}
