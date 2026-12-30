//! Run the timing comparison with
//! cargo test -p stencila-schema --test dispatch -- --ignored --nocapture

use std::{hint::black_box, time::Instant};

use eyre::Result;
use serde::de::DeserializeOwned;
use stencila_schema::{Article, Block, CodeChunk, Figure, Inline, Node, Text};

#[test]
#[ignore = "manual deserialization benchmark"]
#[allow(clippy::print_stderr)]
fn benchmark() -> Result<()> {
    fn measure<T: DeserializeOwned>(label: &str, input: &str, iterations: u32) -> Result<()> {
        let mut samples = [0; 7];
        for sample in &mut samples {
            let start = Instant::now();
            for _ in 0..iterations {
                black_box(serde_json::from_str::<T>(black_box(input))?);
            }
            *sample = start.elapsed().as_nanos() / u128::from(iterations);
        }
        samples.sort_unstable();
        eprintln!("{label}: {} ns", samples[3]);
        Ok(())
    }

    let text = r#"{"type":"Text","value":"Hello, world!"}"#;
    let paragraph = format!(r#"{{"type":"Paragraph","content":[{text}]}}"#);
    let content = [paragraph.as_str(); 50].join(",");
    let article = format!(r#"{{"type":"Article","content":[{content}]}}"#);
    measure::<Text>("Text", text, 1000)?;
    measure::<Inline>("Inline (Text)", text, 1000)?;
    measure::<Node>("Node (Text)", text, 500)?;
    measure::<Block>("Block (Paragraph)", &paragraph, 500)?;
    measure::<Node>("Node (Article, 50 paragraphs)", &article, 10)?;
    // Exercise direct field lookup, aliases, options, and extra metadata
    // without letting nested content dominate the timings.
    let metadata = r#"{"type":"Article","content":[],"alternate-names":"One,Two","name":"Test","page-end":2,"custom":{"x":"ok"}}"#;
    let figure =
        r#"{"type":"Figure","content":[],"label":"1","name":"Test","alternateNames":["a","b"]}"#;
    let chunk = r#"{"type":"CodeChunk","code":"1+1","programmingLanguage":"python"}"#;
    measure::<Article>("Article (metadata)", metadata, 500)?;
    measure::<Node>("Node (Article, metadata)", metadata, 500)?;
    measure::<Figure>("Figure", figure, 500)?;
    measure::<CodeChunk>("CodeChunk", chunk, 500)?;
    measure::<Node>("Node (integer)", "42", 5000)
}

#[test]
fn nested_entities_in_any_field_order() -> Result<()> {
    let doc = r#"{"content":[{"id":"p","content":{"value":{"string":"hello"},"type":"Text"},"type":"Paragraph"}],"type":"Article","custom":1}"#;
    let Node::Article(article) = serde_json::from_str(doc)? else {
        eyre::bail!("expected a typed Article");
    };
    let [Block::Paragraph(paragraph)] = article.content.as_slice() else {
        eyre::bail!("expected a Paragraph");
    };
    assert_eq!(paragraph.id.as_deref(), Some("p"));
    assert!(matches!(&paragraph.content[..], [Inline::Text(text)] if text.value == "hello"));
    let value = serde_json::to_value(article)?;
    assert_eq!(value["custom"], 1);
    assert_eq!(value["content"][0]["content"][0]["value"], "hello");
    assert!(matches!(
        serde_json::from_value::<Node>(value)?,
        Node::Article(_)
    ));
    Ok(())
}

#[test]
fn primitive_precedence() -> Result<()> {
    for input in [
        "null",
        "true",
        "-1",
        "0",
        "42",
        "18446744073709551615",
        "1.25",
    ] {
        let node = serde_json::from_str::<Node>(input)?;
        let inline = serde_json::from_str::<Inline>(input)?;
        assert_eq!(serde_json::to_string(&node)?, input);
        assert_eq!(serde_json::to_string(&inline)?, input);
        assert!(serde_json::from_str::<Block>(input).is_err());
    }
    assert!(matches!(
        serde_json::from_str::<Node>("42")?,
        Node::Integer(42)
    ));
    assert!(matches!(
        serde_json::from_str::<Inline>("42")?,
        Inline::Integer(42)
    ));
    assert!(matches!(
        serde_json::from_str::<Inline>("18446744073709551615")?,
        Inline::UnsignedInteger(u64::MAX)
    ));
    assert!(matches!(
        serde_json::from_str::<Node>(r#""hello""#)?,
        Node::String(_)
    ));
    assert!(matches!(
        serde_json::from_str::<Node>("[1,2]")?,
        Node::Array(_)
    ));
    assert!(serde_json::from_str::<Inline>(r#""hello""#).is_err());
    Ok(())
}

#[test]
fn object_fallback_is_exclusive_to_node() -> Result<()> {
    for input in [
        r#"{"value":"untyped"}"#,
        r#"{"type":"FutureType","id":"unknown"}"#,
        r#"{"type":1}"#,
        r#"{"type":"Text"}"#,
        r#"{"type":"Text","value":42}"#,
        r#"{"type":"Paragraph","content":[{"type":"FutureType"}]}"#,
    ] {
        let node = serde_json::from_str::<Node>(input)?;
        assert!(matches!(node, Node::Object(_)));
        assert_eq!(serde_json::to_string(&node)?, input);
        assert!(serde_json::from_str::<Inline>(input).is_err());
        assert!(serde_json::from_str::<Block>(input).is_err());
    }
    assert!(serde_json::from_str::<Block>(r#"{"type":"Text","value":"hi"}"#).is_err());
    assert!(serde_json::from_str::<Inline>(r#"{"type":"Paragraph","content":[]}"#).is_err());
    assert!(
        serde_json::from_str::<Inline>(r#"{"type":"Text","type":"Text","value":"hi"}"#).is_err()
    );
    Ok(())
}

#[test]
fn yaml_with_late_tag() -> Result<()> {
    let validator: Node = serde_yaml::from_str("maximum: .inf\ntype: NumberValidator\n")?;
    assert!(matches!(validator, Node::NumberValidator(v) if v.maximum == Some(f64::INFINITY)));
    let heading: Block = serde_yaml::from_str(
        "level: 2\ncontent:\n  - value: Hello\n    type: Text\ntype: Heading\n",
    )?;
    assert!(
        matches!(heading, Block::Heading(h) if h.level == 2 && matches!(&h.content[..], [Inline::Text(t)] if t.value == "Hello"))
    );
    Ok(())
}

/// A failed nested dispatch can silently turn an entire article into an Object.
#[test]
fn conversion_articles_remain_typed() -> Result<()> {
    let mut count = 0;
    for path in glob::glob("../../examples/conversion/*/*.json")? {
        let path = path?;
        let bytes = std::fs::read(&path)?;
        let value: serde_json::Value = serde_json::from_slice(&bytes)?;
        if value["type"] != "Article" {
            continue;
        }
        assert!(
            matches!(serde_json::from_slice::<Node>(&bytes)?, Node::Article(_)),
            "{}",
            path.display()
        );
        count += 1;
    }
    assert!(count > 0);
    Ok(())
}
