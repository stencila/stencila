use pandoc_types::definition::{Block as PandocBlock, Inline as PandocInline, Pandoc};
use stencila_codec::{
    EncodeOptions,
    eyre::{Result, bail},
    stencila_format::Format,
    stencila_schema::{Article, Block, CodeChunk, ExecutionBounds, ExecutionMode, Node, NodeUrl},
};
use stencila_codec_pandoc::{root_from_pandoc, root_to_pandoc};

fn article(chunk: CodeChunk) -> Node {
    Node::Article(Article::new(vec![Block::CodeChunk(chunk)]))
}

#[test]
fn execution_options_round_trip() -> Result<()> {
    for flag in [Some(true), Some(false), None] {
        let node = article(CodeChunk {
            programming_language: Some("python".into()),
            code: "print(42)".into(),
            execution_bounds: Some(ExecutionBounds::Box),
            execution_mode: Some(ExecutionMode::Demand),
            is_echoed: flag,
            is_hidden: flag.map(|value| !value),
            ..Default::default()
        });
        let (doc, info) = root_to_pandoc(&node, Format::Pandoc, &None)?;
        assert!(info.losses.is_empty());
        let (decoded, _) = root_from_pandoc(doc, Format::Pandoc, &None)?;
        assert_eq!(decoded, node);
    }
    Ok(())
}

fn render(format: Format, hidden: bool, echoed: bool, reproducible: bool) -> Result<Pandoc> {
    let node = article(CodeChunk {
        programming_language: Some("python".into()),
        code: "report()".into(),
        outputs: Some(vec![
            Node::String("first".into()),
            Node::String("second".into()),
        ]),
        is_hidden: Some(hidden),
        is_echoed: Some(echoed),
        ..Default::default()
    });
    let (doc, _) = root_to_pandoc(
        &node,
        format,
        &Some(EncodeOptions {
            render: Some(true),
            reproducible: Some(reproducible),
            ..Default::default()
        }),
    )?;
    Ok(doc)
}

#[test]
fn echo_and_output_visibility_are_independent() -> Result<()> {
    assert!(render(Format::Odt, true, false, false)?.blocks.is_empty());
    let doc = render(Format::Odt, true, true, false)?;
    let [PandocBlock::CodeBlock(attr, code)] = doc.blocks.as_slice() else {
        bail!("Expected only the echoed source")
    };
    assert_eq!(code, "report()");
    assert_eq!(attr.classes, ["python"]);

    let doc = render(Format::Odt, false, true, false)?;
    let [PandocBlock::CodeBlock(..), first, second] = doc.blocks.as_slice() else {
        bail!("Expected echoed code followed by both outputs")
    };
    assert!(serde_json::to_string(first)?.contains("first"));
    assert!(serde_json::to_string(second)?.contains("second"));
    Ok(())
}

#[test]
fn reproducible_chunks_use_one_link_without_exposing_hidden_outputs() -> Result<()> {
    for (format, hidden, echoed) in [
        (Format::Odt, false, true),
        (Format::Odt, true, false),
        (Format::Docx, true, true),
        (Format::GDocx, true, true),
    ] {
        let doc = render(format, hidden, echoed, true)?;
        let [PandocBlock::Para(inlines)] = doc.blocks.as_slice() else {
            bail!("Expected one paragraph per chunk")
        };
        let [PandocInline::Link(_, content, target)] = inlines.as_slice() else {
            bail!("Expected one link per chunk")
        };
        let text = serde_json::to_string(content)?;
        assert_eq!(text.contains("report()"), echoed);
        assert_eq!(text.contains("first"), !hidden);
        assert_eq!(text.contains("second"), !hidden);
        let url: NodeUrl = target.url.parse()?;
        if let Some(Node::CodeChunk(chunk)) = url.embedded_node::<Node>()? {
            assert!(chunk.outputs.is_none());
        }
    }
    Ok(())
}
