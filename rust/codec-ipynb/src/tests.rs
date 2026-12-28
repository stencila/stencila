use super::*;

fn decode_cells(cells: Value) -> Result<(Node, Losses)> {
    let notebook = json!({
        "nbformat": 4, "nbformat_minor": 5,
        "metadata": {"kernelspec": {"name":"python3", "display_name":"Python", "language":"python"}},
        "cells": cells,
    });
    node_from_notebook(parse_notebook(&notebook.to_string())?)
}

fn encode_cells(node: &Node) -> Result<Value> {
    let (notebook, _) = node_to_notebook(node)?;
    let mut value: Value = serde_json::from_str(&serialize_notebook(&notebook)?)?;
    Ok(value["cells"].take())
}

#[test]
fn source_and_execution_details() -> Result<()> {
    let (node, _) = decode_cells(json!([
        {"cell_type":"code", "metadata":{"stencila":{"label":"A"}, "vscode":{}},
         "source":["x = '''a\n","b'''"], "execution_count":7, "outputs":[
             {"output_type":"execute_result","execution_count":7,"metadata":{},"data":{"text/plain":"42"}},
             {"output_type":"stream","name":"stderr","text":"warning"},
             {"output_type":"error","ename":"ValueError","evalue":"bad","traceback":["a","b"]}
         ]},
        {"cell_type":"raw","metadata":{},"source":["a\n","b","c"]}
    ]))?;
    let decoded = serde_json::to_value(&node)?;
    let messages = &decoded["content"][0]["executionMessages"];
    assert_eq!(messages[0]["level"], "Warning");
    assert_eq!(messages[1]["level"], "Exception");
    let cells = encode_cells(&node)?;
    assert_eq!(cells[0]["source"][0], "x = '''a\nb'''");
    assert_eq!(cells[1]["source"][0], "a\nbc");
    assert_eq!(cells[0]["metadata"]["vscode"]["languageId"], "python");
    let outputs = &cells[0]["outputs"];
    assert_eq!(outputs[0]["execution_count"], 7);
    assert_eq!(outputs[1]["name"], "stderr");
    assert_eq!(outputs[1]["text"], json!(["warning"]));
    assert_eq!(outputs[2]["ename"], "ValueError");
    assert_eq!(outputs[2]["traceback"], json!(["a", "b"]));
    Ok(())
}

fn with_output(data: Value) -> Result<(Node, Losses)> {
    decode_cells(
        json!([{"cell_type":"code", "metadata":{}, "source":"", "execution_count":1,
            "outputs":[{"output_type":"execute_result","execution_count":1,"metadata":{},"data":data}]
        }]),
    )
}

#[test]
fn images_round_trip() -> Result<()> {
    for mime in ["image/png", "image/jpeg", "image/gif"] {
        let (node, _) = with_output(json!({mime:"YWJj"}))?;
        let cells = encode_cells(&node)?;
        assert_eq!(cells[0]["outputs"][0]["data"][mime], "YWJj");
    }
    let (node, _) = with_output(json!({"image/svg+xml":["<svg>\n","</svg>"]}))?;
    let value = serde_json::to_value(&node)?;
    let url = &value["content"][0]["outputs"][0]["contentUrl"];
    assert_eq!(
        url,
        &format!(
            "data:image/svg+xml;base64,{}",
            STANDARD.encode("<svg>\n</svg>")
        )
    );
    let cells = encode_cells(&node)?;
    assert_eq!(
        cells[0]["outputs"][0]["data"]["image/svg+xml"],
        json!(["<svg>\n", "</svg>"])
    );
    Ok(())
}

#[test]
fn json_outputs_keep_their_types() -> Result<()> {
    for value in [
        json!([1,{"nested":false}]),
        json!("hello"),
        json!(42),
        json!(1.5),
        json!(true),
        Value::Null,
    ] {
        let (node, _) = with_output(json!({"application/json":value}))?;
        let cells = encode_cells(&node)?;
        assert_eq!(
            cells[0]["outputs"][0]["data"].get("application/json"),
            Some(&value)
        );
    }
    Ok(())
}

#[test]
fn mime_preference_is_independent_of_order() {
    use jupyter_protocol::{Media, MediaType};
    for mut content in [
        vec![
            MediaType::Html("<b>x</b>".into()),
            MediaType::Plain("x".into()),
        ],
        vec![
            MediaType::Plain("x".into()),
            MediaType::Html("<b>x</b>".into()),
        ],
    ] {
        let mut losses = Losses::default();
        let node = node_from_media(
            Media {
                content: content.clone(),
            },
            &mut losses,
        );
        assert_eq!(node, Node::String("x".into()));
        assert!(
            losses
                .iter()
                .any(|(name, _)| name == "Output.alternativeRepresentations")
        );
        content.push(MediaType::Json(json!([1, 2])));
        assert!(matches!(
            node_from_media(Media { content }, &mut losses),
            Node::Array(_)
        ));
    }
}

#[test]
fn attachments_are_scoped_to_their_cells() -> Result<()> {
    let (node, _) = decode_cells(json!([
        {"cell_type":"markdown","metadata":{},"source":"![a](attachment:p.png)",
         "attachments":{"p.png":{"image/png":"YWJj"}}},
        {"cell_type":"markdown","metadata":{},"source":"inline ![b](attachment:p.png)",
         "attachments":{"p.png":{"image/png":["ZG","Vm"]}}}
    ]))?;
    let cells = encode_cells(&node)?;
    let map = cells[0]["attachments"]
        .as_object()
        .ok_or_else(|| eyre!("missing attachments"))?;
    assert_eq!(map.len(), 2);
    assert_eq!(map["p.png"]["image/png"], "YWJj");
    assert!(map.values().any(|bundle| bundle["image/png"] == "ZGVm"));
    let (again, losses) = decode_cells(cells)?;
    assert!(
        !losses
            .iter()
            .any(|(name, _)| name.starts_with("MarkdownCell."))
    );
    let decoded = serde_json::to_string(&again)?;
    assert!(decoded.contains("data:image/png;base64,YWJj"));
    assert!(decoded.contains("data:image/png;base64,ZGVm"));
    Ok(())
}

#[test]
fn reports_discarded_content() -> Result<()> {
    let (_, losses) = decode_cells(json!([{"cell_type":"markdown","metadata":{"tags":["a"]},
        "source":"text","attachments":{"unused.png":{"image/png":"YWJj"}}}]))?;
    for expected in ["Cell.metadata", "MarkdownCell.attachments"] {
        assert!(losses.iter().any(|(name, _)| name == expected));
    }
    let article = Article {
        title: Some(vec![Inline::Text(
            stencila_codec::stencila_schema::Text::new("Title".into()),
        )]),
        ..Default::default()
    };
    let (_, losses) = node_to_notebook(&Node::Article(article))?;
    assert!(losses.iter().any(|(name, _)| name == "Article.title"));
    Ok(())
}

#[test]
fn reports_style_dropped_by_myst() -> Result<()> {
    use stencila_codec::stencila_schema::StyledBlock;
    let styled = Block::StyledBlock(StyledBlock::new("code".into(), Vec::new()));
    let (_, losses) = node_to_notebook(&Node::Article(Article::new(vec![styled])))?;
    assert!(losses.iter().any(|(name, _)| name == "StyledBlock.code"));
    Ok(())
}

#[test]
fn simple_code_cell_has_no_losses() -> Result<()> {
    let notebook = parse_notebook(&json!({
        "nbformat":4,"nbformat_minor":5,"metadata":{},
        "cells":[{"cell_type":"code","source":"1","metadata":{},"execution_count":null,"outputs":[]}]
    }).to_string())?;
    let (node, decode_losses) = node_from_notebook(notebook)?;
    assert!(decode_losses.is_empty());
    let (_, encode_losses) = node_to_notebook(&node)?;
    assert!(encode_losses.is_empty());
    Ok(())
}
