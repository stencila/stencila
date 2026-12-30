// Shared Rust options must stay flattened under the original node type.
use eyre::Result;
use serde_json::{Value, json};
use stencila_codec_automerge_trait::{AutomergeDoc, FromAutomerge, ToAutomerge};
use stencila_schema::Node;

fn examples() -> Vec<Value> {
    let mut examples = vec![
        json!({"type":"CallArgument","name":"x","code":"42","label":"input","executionCount":2}),
        json!({"type":"CallBlock","source":"demo.smd","arguments":[],"executionCount":3}),
        json!({"type":"IncludeBlock","source":"demo.smd","executionInstance":"run"}),
        json!({"type":"MathInline","code":"x","mathml":"<math><mi>x</mi></math>"}),
        json!({"type":"StyledBlock","code":"color: red","content":[],"classList":"warning","css":".warning { color: red; }"}),
        json!({"type":"Enumeration","description":"enum","alternateNames":["alias"]}),
        json!({"type":"PropertyValue","value":"42","name":"answer","url":"https://example.org"}),
    ];
    for tag in ["ConvertAction", "CreateAction", "ExecuteAction"] {
        examples.push(json!({"type":tag,"name":"action","description":"test"}));
        examples.push(json!({"type":tag,"name":"action","instrument":{"type":"SoftwareApplication","name":"tool"}}));
        examples.push(json!({"type":tag,"name":"action","description":"test","instrument":"tool"}));
    }
    for tag in ["Evidence", "Protocol", "Question", "Request"] {
        examples.push(json!({"type":tag,"content":[],"name":"test","alternateNames":["one","two"],"keywords":["example"]}));
    }
    examples
}

#[test]
fn round_trip_shared_options() -> Result<()> {
    for value in examples() {
        let node: Node = serde_json::from_value(value.clone())?;
        assert_eq!(node.node_type().to_string(), value["type"]);
        assert_eq!(serde_json::to_value(&node)?, value);
        let mut store = AutomergeDoc::new();
        node.dump(&mut store)?;
        let loaded = Node::load(&store)?;
        assert_eq!(loaded, node);
    }
    Ok(())
}
