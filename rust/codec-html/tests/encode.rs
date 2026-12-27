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
