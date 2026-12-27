use stencila_codec::{
    eyre::Result,
    stencila_schema::shortcuts::{art, p, t},
};
use stencila_codec_html::decode;

#[test]
fn body_in_fragment_text_does_not_require_a_body_tag() -> Result<()> {
    let (node, _) = decode("<p>Somebody</p>", None)?;
    assert_eq!(node, art([p([t("Somebody")])]));
    Ok(())
}

#[test]
fn separates_document_metadata_and_skips_non_content() -> Result<()> {
    use stencila_codec::stencila_schema::{Article, Node, Object, Primitive};
    let (node, _) = decode(
        r#"<html lang="mi"><head><title>A &amp; B</title></head>
        <style>p { color: red }</style><p>Kia<script>run()</script> ora</p>
        <template><p>Hidden</p></template></html>"#,
        None,
    )?;
    let mut expected = Article::new(vec![p([t("Kia ora")])]);
    expected.title = Some(vec![t("A & B")]);
    expected.options.extra = Some(Object::from([("lang", Primitive::String("mi".into()))]));
    assert_eq!(node, Node::Article(expected));
    Ok(())
}

#[test]
fn decodes_character_references_once_in_text_and_attributes() -> Result<()> {
    use stencila_codec::stencila_schema::{ImageObject, Inline, Link};
    let (node, _) = decode(
        r#"<p>A &amp; B &#x26; &#38; &amp;lt; <a HREF="?a=1&amp;b=2" TITLE="&quot;link&quot;">go</a><img SRC="x&amp;y" ALT="&copy;" title="A &amp; B"></p>"#,
        None,
    )?;
    assert_eq!(
        node,
        art([p([
            t("A & B & & &lt; "),
            Inline::Link(Link {
                target: "?a=1&b=2".into(),
                title: Some("\"link\"".into()),
                content: vec![t("go")],
                ..Default::default()
            }),
            Inline::ImageObject(ImageObject {
                content_url: "x&y".into(),
                caption: Some(vec![t("©")]),
                title: Some(vec![t("A & B")]),
                ..Default::default()
            })
        ])])
    );
    Ok(())
}

#[test]
fn groups_adjacent_inlines_and_collapses_only_html_whitespace() -> Result<()> {
    use stencila_codec::stencila_schema::shortcuts::{em, sec, stg};
    let (node, _) = decode(
        "<div>  Read\n <em>this</em>  now. <b>Yes</b>!<p> a&nbsp; b<br> c </p>\nEnd</div>",
        None,
    )?;
    assert_eq!(
        node,
        art([sec([
            p([
                t("Read "),
                em([t("this")]),
                t(" now. "),
                stg([t("Yes")]),
                t("!")
            ]),
            p([t("a\u{a0} b\nc")]),
            p([t("End")]),
        ])])
    );
    Ok(())
}

#[test]
fn preserves_internal_links_and_html_case_insensitivity() -> Result<()> {
    use stencila_codec::stencila_schema::{Block, Heading, shortcuts::lnk};
    let (node, _) = decode(
        r##"<BODY><P><A HREF="#One">Go</A><BR>now</p><H2 ID="One">Target</H2></BODY>"##,
        None,
    )?;
    assert_eq!(
        node,
        art([
            p([lnk([t("Go")], "#One"), t("\nnow")]),
            Block::Heading(Heading {
                id: Some("One".into()),
                level: 2,
                content: vec![t("Target")],
                ..Default::default()
            }),
        ])
    );
    Ok(())
}

#[test]
fn script_markup_does_not_swallow_following_paragraphs() -> Result<()> {
    let (node, _) = decode(
        r#"<body><script>if (a < b) write("<P>");</script><p>Visible</p></body>"#,
        None,
    )?;
    assert_eq!(node, art([p([t("Visible")])]));
    Ok(())
}

#[test]
fn keeps_classes_and_inline_css_separate() -> Result<()> {
    use stencila_codec::stencila_schema::{Block, Inline, StyledBlock, StyledInline};
    let (node, _) = decode(
        r#"<div class="chapter" style="color: red"><span class="name">Text</span></div>"#,
        None,
    )?;
    let mut span = StyledInline::new("".into(), vec![t("Text")]);
    span.options.class_list = Some("name".into());
    let mut div = StyledBlock::new("color: red".into(), vec![p([Inline::StyledInline(span)])]);
    div.options.class_list = Some("chapter".into());
    div.style_language = Some("css".into());
    assert_eq!(node, art([Block::StyledBlock(div)]));
    Ok(())
}

#[test]
fn reports_unsupported_markup_without_discarding_its_text() -> Result<()> {
    let (node, info) = decode(
        "<aside><p align='right'>A <mark>word</mark>.</p></aside>",
        None,
    )?;
    assert_eq!(
        info.losses.iter().collect::<Vec<_>>(),
        [("aside", 1), ("mark", 1), ("p@align", 1)]
    );
    assert_eq!(node, art([p([t("A word.")])]));
    Ok(())
}

#[test]
fn keeps_lists_nested_inside_their_items_and_quotes() -> Result<()> {
    use stencila_codec::stencila_schema::{
        ListItem,
        shortcuts::{li, ol, qb, ul},
    };
    let (node, info) = decode(
        "<blockquote><ol><li>One<ul><li>Nested</li></ul></li><li>Two</li></ol></blockquote>",
        None,
    )?;
    assert_eq!(
        node,
        art([qb([ol([
            ListItem::new(vec![p([t("One")]), ul([li([t("Nested")])])]),
            li([t("Two")])
        ])])])
    );
    assert!(info.losses.is_empty());
    Ok(())
}

#[test]
fn preserves_code_whitespace_and_language() -> Result<()> {
    use stencila_codec::stencila_schema::shortcuts::{cb, ci};
    let (node, info) = decode(
        "<pre><code class='language-rust'>    a &lt; b\n    c &amp; d\n</code></pre><p>See <code>x  + y</code>.</p>",
        None,
    )?;
    assert_eq!(
        node,
        art([
            cb("    a < b\n    c & d\n", Some("rust")),
            p([t("See "), ci("x  + y"), t(".")])
        ])
    );
    assert!(info.losses.is_empty());
    Ok(())
}

#[test]
fn keeps_table_captions_header_rows_and_cell_spans() -> Result<()> {
    use stencila_codec::stencila_schema::{
        Block, Table, TableRowType,
        shortcuts::{td, th, tr},
    };
    let (node, info) = decode(
        "<table><caption>Results</caption><thead><tr><th colspan='2'>Values</th></tr></thead><tbody><tr><td>1</td><td>2</td></tr></tbody></table>",
        None,
    )?;
    let mut header = th([t("Values")]);
    header.options.column_span = Some(2);
    let mut first = tr([header]);
    first.row_type = Some(TableRowType::HeaderRow);
    let table = Table {
        caption: Some(vec![p([t("Results")])]),
        rows: vec![first, tr([td([t("1")]), td([t("2")])])],
        ..Default::default()
    };
    assert_eq!(node, art([Block::Table(table)]));
    assert!(info.losses.is_empty());
    Ok(())
}

#[test]
fn separates_figure_content_and_caption() -> Result<()> {
    use stencila_codec::stencila_schema::{
        Block, Figure,
        shortcuts::{em, img},
    };
    let (node, info) = decode(
        "<figure id='f1'><img src='plot.png'><figcaption>Plot <em>one</em></figcaption></figure>",
        None,
    )?;
    assert_eq!(
        node,
        art([Block::Figure(Figure {
            id: Some("f1".into()),
            content: vec![p([img("plot.png")])],
            caption: Some(vec![p([t("Plot "), em([t("one")])])]),
            ..Default::default()
        })])
    );
    assert!(info.losses.is_empty());
    Ok(())
}

#[test]
fn collapses_whitespace_through_nested_spans() -> Result<()> {
    use stencila_codec::stencila_schema::shortcuts::em;
    let (node, _) = decode(
        "<p>Read <span> </span> <em>  this </em> now <span></span></p>",
        None,
    )?;
    assert_eq!(node, art([p([t("Read "), em([t("this")]), t(" now")])]));
    Ok(())
}

#[tokio::test]
async fn standalone_round_trip_preserves_visible_content_and_metadata() -> Result<()> {
    use stencila_codec::{Codec, EncodeOptions};
    use stencila_codec_html::HtmlCodec;

    let (article, _) = decode(
        r#"<html lang="mi"><head><title>R&amp;D</title></head><body>
            <h2 id="two">Two</h2><p>Read <em>this</em> <a href="?a=1&amp;b=2">link</a>.</p>
            <pre>    x &lt; y
</pre></body></html>"#,
        None,
    )?;
    for compact in [false, true] {
        let (encoded, _) = HtmlCodec
            .to_string(
                &article,
                Some(EncodeOptions {
                    compact: Some(compact),
                    standalone: Some(true),
                    ..Default::default()
                }),
            )
            .await?;
        let (decoded, _) = decode(&encoded, None)?;
        assert_eq!(decoded, article, "{encoded}");
    }
    Ok(())
}

#[test]
fn closing_tags_with_spaces_preserve_sibling_blocks() -> Result<()> {
    let (node, _) = decode(r#"<P title="A > B">One</p ><P>Two</P>"#, None)?;
    assert_eq!(node, art([p([t("One")]), p([t("Two")])]));
    Ok(())
}

#[test]
fn finds_language_among_syntax_highlighting_classes() -> Result<()> {
    use stencila_codec::stencila_schema::shortcuts::cb;
    let (node, info) = decode(
        "<pre><code class='highlight language-rust'>x</code></pre>",
        None,
    )?;
    assert_eq!(node, art([cb("x", Some("rust"))]));
    assert_eq!(info.losses.iter().collect::<Vec<_>>(), [("code@class", 1)]);
    Ok(())
}

#[test]
fn honors_body_language_and_records_dropped_root_attributes() -> Result<()> {
    use stencila_codec::stencila_schema::{Article, Node, Object, Primitive};
    let (node, info) = decode(
        r#"<html lang="en"><body lang="fr" class="page"><p>Bonjour</p></body></html>"#,
        None,
    )?;
    let mut expected = Article::new(vec![p([t("Bonjour")])]);
    expected.options.extra = Some(Object::from([("lang", Primitive::String("fr".into()))]));
    assert_eq!(node, Node::Article(expected));
    assert_eq!(info.losses.iter().collect::<Vec<_>>(), [("body@class", 1)]);
    Ok(())
}

#[test]
fn preserves_section_boundaries_quotes_and_thematic_breaks() -> Result<()> {
    use stencila_codec::stencila_schema::{
        Block, ThematicBreak,
        shortcuts::{qi, sec},
    };
    let (node, info) = decode("<section>She said <q>yes</q>.<hr>End.</section>", None)?;
    assert_eq!(
        node,
        art([sec([
            p([t("She said "), qi([t("yes")]), t(".")]),
            Block::ThematicBreak(ThematicBreak::new()),
            p([t("End.")])
        ])])
    );
    assert!(info.losses.is_empty());
    Ok(())
}

#[test]
fn optional_paragraph_end_tags_do_not_merge_blocks() -> Result<()> {
    use stencila_codec::stencila_schema::shortcuts::{em, sec};
    let (node, info) = decode("<div><p>One <em>word</em><p>Two</div><p>Three", None)?;
    assert_eq!(
        node,
        art([
            sec([p([t("One "), em([t("word")])]), p([t("Two")])]),
            p([t("Three")])
        ])
    );
    assert!(info.losses.is_empty());
    Ok(())
}

#[test]
fn optional_list_item_end_tags_respect_nested_lists() -> Result<()> {
    use stencila_codec::stencila_schema::{
        ListItem,
        shortcuts::{li, ol, ul},
    };
    let (node, info) = decode("<ul><li>A<ol><li>1<li>2</ol><li><p>B</ul><p>End", None)?;
    assert_eq!(
        node,
        art([
            ul([
                ListItem::new(vec![p([t("A")]), ol([li([t("1")]), li([t("2")])])]),
                li([t("B")])
            ]),
            p([t("End")])
        ])
    );
    assert!(info.losses.is_empty());
    Ok(())
}

#[test]
fn optional_table_end_tags_keep_rows_and_nested_tables_separate() -> Result<()> {
    use stencila_codec::stencila_schema::{
        TableCell, TableRowType,
        shortcuts::{tbl, td, th, tr},
    };
    let (node, info) = decode(
        "<table><thead><tr><th>A<th>B<tbody><tr><td>1<td><table><tr><td>2</table><tr><td>3<td>4</table><p>End",
        None,
    )?;
    let mut header = tr([th([t("A")]), th([t("B")])]);
    header.row_type = Some(TableRowType::HeaderRow);
    let inner = tbl([tr([td([t("2")])])]);
    let first = tr([td([t("1")]), TableCell::new(vec![inner])]);
    let second = tr([td([t("3")]), td([t("4")])]);
    assert_eq!(node, art([tbl([header, first, second]), p([t("End")])]));
    assert!(info.losses.is_empty());
    Ok(())
}

#[test]
fn omitted_head_end_does_not_hide_the_body() -> Result<()> {
    use stencila_codec::stencila_schema::{Article, Node};
    let mut expected = Article::new(vec![p([t("Visible")])]);
    expected.title = Some(vec![t("Report")]);
    for start in ["<body>", ""] {
        let html = format!(
            "<html><head><title>Report</title><meta charset='utf-8'>{start}<p>Visible</html>"
        );
        let (node, _) = decode(&html, None)?;
        assert_eq!(node, Node::Article(expected.clone()));
    }
    Ok(())
}

#[test]
fn plain_body_text_ends_an_optional_head() -> Result<()> {
    use stencila_codec::stencila_schema::{Article, Node};
    let expected = Node::Article(Article {
        title: Some(vec![t("Report")]),
        content: vec![p([t("Visible")])],
        ..Default::default()
    });
    for html in [
        "<head><title>Report</title> Visible",
        "<title>Report</title> Visible",
    ] {
        let (node, _) = decode(html, None)?;
        assert_eq!(node, expected);
    }
    Ok(())
}

#[test]
fn decodes_unquoted_link_and_image_paths_without_losing_siblings() -> Result<()> {
    use stencila_codec::stencila_schema::shortcuts::{img, lnk};
    let (node, info) = decode(
        "<p><A HREF=https://example.org/path?a=1&amp;b=2>Visit</A> <IMG SRC=/images/photo.jpg> end</p>",
        None,
    )?;
    assert_eq!(
        node,
        art([p([
            lnk([t("Visit")], "https://example.org/path?a=1&b=2"),
            t(" "),
            img("/images/photo.jpg"),
            t(" end")
        ])])
    );
    assert!(info.losses.is_empty());
    Ok(())
}

#[test]
fn unknown_inline_markup_does_not_split_an_implicit_paragraph() -> Result<()> {
    use stencila_codec::stencila_schema::shortcuts::{sec, stg};
    let (node, info) = decode(
        "<div>Before <mark>some <b>bold</b> words</mark> after.<p>Next</p></div>",
        None,
    )?;
    assert_eq!(
        node,
        art([sec([
            p([t("Before some "), stg([t("bold")]), t(" words after.")]),
            p([t("Next")])
        ])])
    );
    assert_eq!(info.losses.iter().collect::<Vec<_>>(), [("mark", 1)]);
    Ok(())
}

#[test]
fn boolean_list_attributes_do_not_hide_link_targets() -> Result<()> {
    use stencila_codec::stencila_schema::{Block, List, ListOrder, shortcuts::li};
    let (node, info) = decode("<ol REVERSED ID=steps><li>Last</li></ol>", None)?;
    assert_eq!(
        node,
        art([Block::List(List {
            id: Some("steps".into()),
            order: ListOrder::Descending,
            items: vec![li([t("Last")])],
            ..Default::default()
        })])
    );
    assert!(info.losses.is_empty());
    Ok(())
}

#[test]
fn doctype_before_a_fragment_is_not_visible_text() -> Result<()> {
    let (node, _) = decode("<!DOCTYPE html><p>Somebody</p>", None)?;
    assert_eq!(node, art([p([t("Somebody")])]));
    Ok(())
}
