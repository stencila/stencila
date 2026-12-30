//! Tests of serialization/deserialization for schema types
//!
//! See also tests in the `codec-json` crate.

use std::str::FromStr;

use eyre::{Result, bail};
use indexmap::IndexMap;
use itertools::Itertools;

use stencila_schema::{Array, Article, DateTime, IntegerOrString, Node, Object, Primitive};

/// Test that unrecognized keys are collected into the `Article.extra`
/// primitive [`Object`].
#[test]
fn article_extra() -> Result<()> {
    let yaml = r"
type: Article

# Schema properties with aliases
date: 2025-01-01
pageStart: 1
page-end: 2

# Other properties collected into extra
extra-string: Hello world
extraint: 42
extra_array: [1.23, 456, ABC]
extraObject:
    a:
        a1: 123
    b: [1, 2, 3]

content: []
";

    let article: Article = serde_yaml::from_str(yaml)?;

    assert_eq!(
        article.date_published,
        DateTime::from_str("2025-01-01").ok()
    );
    assert_eq!(
        article.options.page_start,
        Some(IntegerOrString::Integer(1))
    );
    assert_eq!(article.options.page_end, Some(IntegerOrString::Integer(2)));

    let Some(extra) = article.options.extra else {
        bail!("expected an extra object")
    };
    assert_eq!(
        extra.keys().join(","),
        "extra-string,extraint,extra_array,extraObject"
    );
    assert_eq!(
        extra.get("extra-string"),
        Some(&Primitive::String("Hello world".into()))
    );
    assert_eq!(extra.get("extraint"), Some(&Primitive::Integer(42)));
    assert_eq!(
        extra.get("extra_array"),
        Some(&Primitive::Array(Array(vec![
            Primitive::Number(1.23),
            Primitive::Integer(456),
            Primitive::String("ABC".into())
        ])))
    );

    // Using pattern matching is the most ergonomic way to access deeply nested objects
    let Some(Primitive::Object(object)) = extra.get("extraObject") else {
        bail!("expected an object")
    };
    let Some(Primitive::Array(array)) = object.get("b") else {
        bail!("expected an array")
    };
    let Some(Primitive::Integer(integer)) = array.get(1) else {
        bail!("expected an integer")
    };
    assert_eq!(*integer, 2);

    Ok(())
}

/// Test deserialization of potentially ambiguous JSON string to [`Node`] enum
#[test]
fn ambiguous_value() -> Result<()> {
    // Regression tests for issue https://github.com/stencila/stencila/issues/2616
    // which was due to arrays of string previously being deserialized as a Cord
    assert_eq!(
        serde_json::from_str::<Node>(r#""one""#)?,
        Node::String("one".into())
    );
    assert_eq!(
        serde_json::from_str::<Node>(r#"["one"]"#)?,
        Node::Array(Array(vec![Primitive::String("one".into())]))
    );
    assert_eq!(
        serde_json::from_str::<Node>(r#"["one", "two"]"#)?,
        Node::Array(Array(vec![
            Primitive::String("one".into()),
            Primitive::String("two".into())
        ]))
    );

    // Should be deserialized to Object because does not have a "type" key
    assert_eq!(
        serde_json::from_str::<Node>(r#"{"key": 123}"#)?,
        Node::Object(Object(IndexMap::from([(
            "key".into(),
            Primitive::Integer(123),
        )])))
    );

    // A string property on a generic object carries no special meaning.
    assert_eq!(
        serde_json::from_str::<Node>(r#"{"number": 1.23, "string": "one"}"#)?,
        Node::Object(Object(IndexMap::from([
            ("number".into(), Primitive::Number(1.23),),
            ("string".into(), Primitive::String("one".into()),)
        ])))
    );

    Ok(())
}

#[test]
fn flattened_fields_and_aliases() -> Result<()> {
    use stencila_schema::{Figure, FigureOptions};

    let figure: Figure = serde_json::from_str(
        r#"{
        "alternate-name": "One, Two", "unknown": {"x": 1},
        "label_automatically": true, "content": [], "type": "Figure"
    }"#,
    )?;
    let options: FigureOptions = serde_json::from_str(r#"{"alternateNames":["One","Two"]}"#)?;
    assert_eq!(*figure.options, options);
    assert_eq!(figure.label_automatically, Some(true));
    let json = serde_json::to_value(&figure)?;
    assert_eq!(json["alternateNames"], serde_json::json!(["One", "Two"]));
    assert!(json.get("unknown").is_none());
    assert_eq!(serde_json::from_value::<Figure>(json)?, figure);
    Ok(())
}

#[test]
fn flattened_fields_validate_input() {
    for input in [
        r#"{"content":[]}"#,
        r#"{"type":"Figure","content":[]}"#,
        r#"{"type":"Article"}"#,
        r#"{"type":"Article","content":[],"id":null,"id":"a"}"#,
        r#"{"type":"Article","content":[],"pageStart":null,"page-start":2}"#,
        r#"{"type":"Article","content":[],"pageStart":{}}"#,
    ] {
        assert!(serde_json::from_str::<Article>(input).is_err(), "{input}");
    }
}

#[test]
fn flattened_empty_extra_and_editable_code() -> Result<()> {
    let article: Article = serde_json::from_str(r#"{"type":"Article","content":[]}"#)?;
    assert!(article.options.extra.is_none());
    let chunk: stencila_schema::CodeChunk =
        serde_yaml::from_str("code: {string: x}\nprogramming-language: python\ntype: CodeChunk")?;
    assert_eq!(chunk.code, "x");
    assert_eq!(chunk.programming_language.as_deref(), Some("python"));
    Ok(())
}

#[test]
fn shared_options_keep_distinct_node_tags_and_flattened_fields() -> Result<()> {
    for tag in ["Claim", "Evidence", "Protocol", "Question", "Request"] {
        let json = serde_json::json!({
            "type": tag, "content": [], "alternate-name": "One, Two", "custom": 42
        });
        let node: Node = serde_json::from_value(json)?;
        assert_eq!(node.node_type().to_string(), tag);
        let value = serde_json::to_value(node)?;
        assert_eq!(value["type"], tag);
        assert_eq!(value["alternateNames"], serde_json::json!(["One", "Two"]));
        assert_eq!(value["custom"], 42);
        assert!(value.get("options").is_none());
    }
    Ok(())
}
