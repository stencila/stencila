use insta::assert_yaml_snapshot;
use stencila_codec::{
    eyre::{Result, bail},
    stencila_schema::{Article, Block, Inline, Node, Paragraph},
};

/// Inline HTML is transformed to Stencila nodes
#[test]
fn inlines() -> Result<()> {
    fn decode(md: &str) -> Result<Vec<Inline>> {
        let (Node::Article(Article { content, .. }), ..) =
            stencila_codec_markdown::decode(md, None)?
        else {
            bail!("Expected an Article")
        };

        let Some(Block::Paragraph(Paragraph { content, .. })) = content.first() else {
            bail!("Expected a Paragraph")
        };

        Ok(content.clone())
    }

    assert_yaml_snapshot!(
        decode("Some <sup>super</sup> and <sub>sub</sub>.")?,
        @r#"
    - type: Text
      value: "Some "
    - type: Superscript
      content:
        - type: Text
          value: super
    - type: Text
      value: " and "
    - type: Subscript
      content:
        - type: Text
          value: sub
    - type: Text
      value: "."
    "#);

    assert_yaml_snapshot!(
        decode(r#"A <a href="http://example.org" title="title">link</a>"#)?,
        @r#"
    - type: Text
      value: "A "
    - type: Link
      content:
        - type: Text
          value: link
      target: "http://example.org"
      title: title
    "#);

    // Autolinks can not be enabled anymore because they interfere with parsing of <a> and <img>
    assert_yaml_snapshot!(
        decode(r#"Not a http://example.org link"#)?,
        @r#"
    - type: Text
      value: "Not a http://example.org link"
    "#);

    assert_yaml_snapshot!(
        decode(r#"An <img src="http://example.org/image.png">."#)?,
        @r#"
    - type: Text
      value: "An "
    - type: ImageObject
      contentUrl: "http://example.org/image.png"
    - type: Text
      value: "."
    "#);

    assert_yaml_snapshot!(
        decode("Some <em>emphasis</em>.")?,
        @r#"
    - type: Text
      value: "Some "
    - type: Emphasis
      content:
        - type: Text
          value: emphasis
    - type: Text
      value: "."
    "#);

    assert_yaml_snapshot!(
        decode("Some <strong>strong</strong>.")?,
        @r#"
    - type: Text
      value: "Some "
    - type: Strong
      content:
        - type: Text
          value: strong
    - type: Text
      value: "."
    "#);

    // Because the `commonmark` parser splits this into text + emphasis + text
    // before we parse it, it is not possible to associate the starting
    // and ending <strong> tags so they just get ignored
    assert_yaml_snapshot!(
        decode("HTML around Markdown is <strong>_not_</strong> supported.")?,
        @r#"
    - type: Text
      value: "HTML around Markdown is "
    - type: Emphasis
      content:
        - type: Text
          value: not
    - type: Text
      value: " supported."
    "#);

    assert_yaml_snapshot!(
        decode("HTML in Markdown _is supported <strong>strong</strong>_.")?,
        @r#"
    - type: Text
      value: "HTML in Markdown "
    - type: Emphasis
      content:
        - type: Text
          value: "is supported "
        - type: Strong
          content:
            - type: Text
              value: strong
    - type: Text
      value: "."
    "#);

    // Other HTML tags are ignored, but not the content between them
    assert_yaml_snapshot!(
        decode(r#"<span class="red">Hello</span> <foo>world</bar>"#)?,
        @r"
    - type: Text
      value: Hello world
    ");

    Ok(())
}
