use insta::assert_snapshot;

use stencila_codec_markdown::preprocess;

/// Check of preprocessing for ensuring empty lines between fenced divs
#[rustfmt::skip]
#[test]
fn colon_divs() {
    // Does not add unnecessary empty lines for lines that are not colon divs
    assert_snapshot!(
        preprocess(""),
        @""
    );
    assert_snapshot!(
        preprocess("Paragraph 1\n\nParagraph 2"),
        @r"
    Paragraph 1

    Paragraph 2
    "
    );
    assert_snapshot!(
        preprocess("# Heading\n\nParagraph 1"),
        @r"
    # Heading

    Paragraph 1
    "
    );

    // Does not add unnecessary empty lines for lines that are not colon divs
    assert_snapshot!(
        preprocess("::: theorem

Abc

:::"),
        @r"
    ::: theorem

    Abc

    :::
    "
    );

    // Adds empty lines where needed
    assert_snapshot!(
        preprocess("::: theorem
Abc
:::"),
        @r"
    ::: theorem

    Abc

    :::
    "
    );
    assert_snapshot!(
        preprocess("::: edit >>
Abc"),
        @r"
    ::: edit >>

    Abc
    "
    );
}

use stencila_codec::{
    DecodeOptions,
    eyre::{Result, bail},
    stencila_format::Format,
    stencila_schema::{Block, Node},
};
use stencila_codec_markdown::decode;

#[test]
fn literal_fences() -> Result<()> {
    let body = r"pattern = r'\(a\)'
<div>
::: note
$$
</div>
```
[>>id]: example
```";
    for marker in ["````", "~~~"] {
        let source = format!("{marker}python exec\n{body}\n{marker}{marker}\n\n# After");
        let (Node::Article(article), _) = decode(
            &source,
            Some(DecodeOptions {
                strict: Some(true),
                ..Default::default()
            }),
        )?
        else {
            bail!("strict mode rejected literal code")
        };
        let [Block::CodeChunk(chunk), Block::Heading(_)] = article.content.as_slice() else {
            bail!("expected chunk and heading")
        };
        assert_eq!(chunk.code.string, body);
        assert!(article.options.comments.is_none());
    }
    Ok(())
}

#[test]
fn myst_literal_fence() -> Result<()> {
    let (Node::Article(article), _) = decode(
        "~~~text\n:::{note}\n~~~",
        Some(DecodeOptions {
            strict: Some(true),
            format: Some(Format::Myst),
            ..Default::default()
        }),
    )?
    else {
        bail!("expected article")
    };
    assert!(
        matches!(article.content.as_slice(), [Block::CodeBlock(code)] if code.code.string == ":::{note}")
    );
    Ok(())
}

#[test]
fn html_closes_before_markdown() -> Result<()> {
    for html in [
        "<div>Hello</div>",
        "<table></table>",
        "<details></details>",
        "<div>\n<div>nested</div>\n</div>",
    ] {
        let (Node::Article(article), _) = decode(&format!("{html}\n\n# After"), None)? else {
            bail!("expected article")
        };
        assert!(
            matches!(article.content.as_slice(), [Block::RawBlock(raw), Block::Heading(_)] if raw.content.string == html)
        );
    }
    Ok(())
}
