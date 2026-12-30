use std::collections::HashMap;

use eyre::{OptionExt, Result};
use pretty_assertions::assert_eq;

use stencila_schema::{
    Array, Article, Block, Inline, Node, Null, Object, Paragraph, Primitive, Text,
};

use stencila_codec_automerge_trait::{AutomergeDoc, FromAutomerge, ToAutomerge};

/// Test loading & dumping of `Primitive` nodes
#[test]
fn primitives() -> Result<()> {
    type Root = HashMap<String, Primitive>;

    // Create base store with various primitives
    let mut base = AutomergeDoc::new();
    let root = Root::from([
        ("null".to_string(), Primitive::Null(Null {})),
        ("bool".to_string(), Primitive::Boolean(true)),
        ("int".to_string(), Primitive::Integer(123)),
        ("uint".to_string(), Primitive::UnsignedInteger(123)),
        ("num".to_string(), Primitive::Number(1.23)),
        ("str".to_string(), Primitive::String("abc".to_string())),
        (
            "array".to_string(),
            Primitive::Array(Array::from([
                Primitive::Boolean(true),
                Primitive::Integer(456),
            ])),
        ),
        (
            "obj".to_string(),
            Primitive::Object(Object::from([("a".to_string(), Primitive::Integer(1))])),
        ),
    ]);
    root.dump(&mut base)?;
    assert_eq!(Root::load(&base)?, root);

    // Fork it
    let mut fork = base.fork();
    let mut root = Root::load(&fork)?;
    assert_eq!(Root::load(&base)?, root);

    // Make modifications, each time merging changes back into
    // store and checking both stores for consistency

    // Change values
    root.insert("null".to_string(), Primitive::Null(Null {}));
    root.insert("bool".to_string(), Primitive::Boolean(false));
    root.insert("int".to_string(), Primitive::Integer(456));
    root.insert("int".to_string(), Primitive::UnsignedInteger(456));
    root.insert("num".to_string(), Primitive::Number(4.56));
    root.insert("str".to_string(), Primitive::String("def".to_string()));
    root.insert(
        "obj".to_string(),
        Primitive::Object(Object::from([("b".to_string(), Primitive::Number(1.23))])),
    );
    root.dump(&mut fork)?;
    assert_eq!(Root::load(&fork)?, root);
    base.merge(&mut fork)?;
    assert_eq!(Root::load(&base)?, root);

    // Change types
    root.insert("null".to_string(), Primitive::String("null".to_string()));
    root.insert("bool".to_string(), Primitive::Number(1.23));
    root.insert("int".to_string(), Primitive::String("abc".to_string()));
    root.insert("num".to_string(), Primitive::Integer(123));
    root.insert("str".to_string(), Primitive::Null(Null {}));
    root.dump(&mut fork)?;
    assert_eq!(Root::load(&fork)?, root);
    base.merge(&mut fork)?;
    assert_eq!(Root::load(&base)?, root);

    Ok(())
}

/// Test loading & dumping of `Option`s
#[test]
fn option() -> Result<()> {
    type Root = HashMap<String, Option<i64>>;

    // Create base store
    let mut base = AutomergeDoc::new();
    let mut root = Root::from([("some".to_string(), Some(42)), ("none".to_string(), None)]);
    root.dump(&mut base)?;
    assert_eq!(
        Root::load(&base)?,
        // Note: key with None is not stored
        Root::from([("some".to_string(), Some(42)),])
    );

    // Change the some value
    root.insert("some".to_string(), Some(21));
    root.dump(&mut base)?;
    assert_eq!(
        Root::load(&base)?,
        Root::from([("some".to_string(), Some(21)),])
    );

    // Change some to None
    root.insert("some".to_string(), None);
    root.dump(&mut base)?;
    assert_eq!(Root::load(&base)?, Root::default());

    Ok(())
}

/// Test loading & dumping of `Text` nodes
#[test]
fn text() -> Result<()> {
    type Root = HashMap<String, Text>;

    // Create base store with a few text nodes
    let mut base = AutomergeDoc::new();
    let root = Root::from([
        ("insert".to_string(), Text::from("abcd")),
        ("delete".to_string(), Text::from("abcd")),
        ("replace".to_string(), Text::from("abcd")),
        ("varied".to_string(), Text::from("abcd")),
    ]);
    root.dump(&mut base)?;
    assert_eq!(Root::load(&base)?, root);

    // Fork it
    let mut fork = base.fork();
    let mut root = Root::load(&fork)?;
    assert_eq!(Root::load(&base)?, root);

    // Make modifications, merge changes back into
    // store and check both stores for consistency

    root.get_mut("insert").ok_or_eyre("missing insert")?.value = String::from("a_bcd");
    root.get_mut("delete").ok_or_eyre("missing delete")?.value = String::from("acd");
    root.get_mut("replace").ok_or_eyre("missing replace")?.value = String::from("a_cd");
    root.get_mut("varied").ok_or_eyre("missing varied")?.value = String::from("_ace");

    root.dump(&mut fork)?;
    assert_eq!(Root::load(&fork)?, root);

    base.merge(&mut fork)?;
    assert_eq!(Root::load(&base)?, root);

    // Make concurrent changes to and checked merged values are as expected

    root.get_mut("varied").ok_or_eyre("missing varied")?.value = String::from("Space");
    let mut fork1 = base.fork();
    root.dump(&mut fork1)?;

    root.get_mut("varied").ok_or_eyre("missing varied")?.value = String::from("ace invaders");
    let mut fork2 = base.fork();
    root.dump(&mut fork2)?;

    base.merge(&mut fork1)?;
    base.merge(&mut fork2)?;

    let actual = &Root::load(&base)?["varied"].value;
    assert_eq!(actual.as_str(), "Space invaders");

    Ok(())
}

/// Test loading & dumping of `Vec`s
#[test]
fn vec() -> Result<()> {
    type Root = HashMap<String, Vec<Text>>;

    // Create base store
    let mut base = AutomergeDoc::new();
    let mut root = Root::from([(
        "vec".to_string(),
        vec![Text::from("one"), Text::from("two")],
    )]);
    root.dump(&mut base)?;
    assert_eq!(Root::load(&base)?, root);

    // Make modifications, merge changes back into
    // store and check store for consistency

    // Add an item
    root.get_mut("vec")
        .ok_or_eyre("missing vec")?
        .push(Text::from("three"));
    root.dump(&mut base)?;
    assert_eq!(Root::load(&base)?, root);

    // Remove an item
    root.get_mut("vec").ok_or_eyre("missing vec")?.remove(1);
    root.dump(&mut base)?;
    assert_eq!(Root::load(&base)?, root);

    Ok(())
}

#[test]
fn resize_scalar_list() -> Result<()> {
    type Root = HashMap<String, Vec<i64>>;
    let mut store = AutomergeDoc::new();
    for values in [
        vec![1, 2],
        vec![1, 2, 3, 4],
        vec![1],
        vec![],
        vec![2, 3],
        vec![1, 2, 2, 3, 4],
        vec![5, 6],
    ] {
        let root = Root::from([("values".into(), values)]);
        root.dump(&mut store)?;
        assert_eq!(Root::load(&store)?, root);
    }
    Ok(())
}

#[test]
fn merge_scalar_deletion_and_edit() -> Result<()> {
    type Root = HashMap<String, Vec<i64>>;
    let root = |values| Root::from([("values".into(), values)]);
    let mut store = AutomergeDoc::new();
    root(vec![1, 2]).dump(&mut store)?;
    let mut fork = store.fork();
    root(vec![2]).dump(&mut store)?;
    root(vec![1, 20]).dump(&mut fork)?;
    store.merge(&mut fork)?;
    assert_eq!(Root::load(&store)?, root(vec![20]));
    Ok(())
}

#[test]
fn merge_list_changes_and_nested_edit() -> Result<()> {
    let text = |value: &str| Inline::Text(Text::from(value));
    for insert in [false, true] {
        let mut store = AutomergeDoc::new();
        Paragraph::new(vec![text("one"), text("two")]).dump(&mut store)?;
        let mut fork = store.fork();
        let mut structural = Paragraph::load(&store)?;
        let mut edited = Paragraph::load(&fork)?;

        if insert {
            structural.content.insert(0, text("zero"));
        } else {
            structural.content.remove(0);
        }
        let Inline::Text(second) = &mut edited.content[1] else {
            eyre::bail!("Expected a text node")
        };
        second.value = String::from("two!");
        structural.dump(&mut store)?;
        edited.dump(&mut fork)?;
        store.merge(&mut fork)?;

        let expected = if insert {
            vec![text("zero"), text("one"), text("two!")]
        } else {
            vec![text("two!")]
        };
        assert_eq!(Paragraph::load(&store)?.content, expected);
    }
    Ok(())
}

#[test]
fn update_unicode_text() -> Result<()> {
    use stencila_codec_automerge_trait::automerge::TextEncoding;

    for encoding in [TextEncoding::UnicodeCodePoint, TextEncoding::Utf16CodeUnit] {
        let mut store = AutomergeDoc::new_with_encoding(encoding);
        for value in ["a", "é", "é🦀", "é🦀漢字", "é🦀字", "e\u{301}🦀字", ""] {
            let text = Text::from(value);
            text.dump(&mut store)?;
            assert_eq!(Text::load(&store)?.value.as_str(), value);
        }
    }
    Ok(())
}

/// Test loading & dumping of `HashMap`s
#[test]
fn hash_map() -> Result<()> {
    type Root = HashMap<String, String>;

    // Create base store with map of strings
    let mut base = AutomergeDoc::new();
    let root = Root::from([
        ("a".to_string(), "one".to_string()),
        ("b".to_string(), "two".to_string()),
        ("c".to_string(), "three".to_string()),
    ]);
    root.dump(&mut base)?;
    assert_eq!(Root::load(&base)?, root);

    // Fork it
    let mut fork = base.fork();
    let mut root = Root::load(&fork)?;
    assert_eq!(Root::load(&base)?, root);

    // Make modifications, each time merging changes back into
    // store and checking both stores for consistency

    // Change an item
    root.insert("a".to_string(), "first".to_string());
    root.dump(&mut fork)?;
    assert_eq!(Root::load(&fork)?, root);
    base.merge(&mut fork)?;
    assert_eq!(Root::load(&base)?, root);

    // Insert an item
    root.insert("d".to_string(), "four".to_string());
    root.dump(&mut fork)?;
    assert_eq!(Root::load(&fork)?, root);
    base.merge(&mut fork)?;
    assert_eq!(Root::load(&base)?, root);

    // Remove an item
    root.remove("b");
    root.dump(&mut fork)?;
    assert_eq!(Root::load(&fork)?, root);
    base.merge(&mut fork)?;
    assert_eq!(Root::load(&base)?, root);

    Ok(())
}

/// Test loading & dumping of `Article`s
#[test]
fn article() -> Result<()> {
    let mut base = AutomergeDoc::new();

    // Default, empty article
    let mut article1 = Article::default();
    article1.dump(&mut base)?;
    assert_eq!(Article::load(&base)?, article1);

    // Add an optional property
    article1.options.alternate_names = Some(vec!["some name".to_string()]);
    article1.dump(&mut base)?;
    assert_eq!(Article::load(&base)?, article1);

    // Add some content
    article1.content.push(Block::Paragraph(Paragraph {
        content: vec![Inline::Text(Text::from("Hello world"))],
        ..Default::default()
    }));
    article1.dump(&mut base)?;
    assert_eq!(Article::load(&base)?, article1);

    Ok(())
}

/// Test loading & dumping of `Node`s
#[test]
fn node() -> Result<()> {
    use serde_json::json;

    let mut base = AutomergeDoc::new();

    // Default, empty article
    let node1: Node = serde_json::from_value(json!({
        "type": "Article",
        "content": []
    }))?;
    node1.dump(&mut base)?;
    assert_eq!(Node::load(&base)?, node1);

    Ok(())
}

#[test]
fn replace_scalar_then_sync_flattened_fields() -> Result<()> {
    use stencila_codec_automerge_trait::{
        AutomergeRead,
        automerge::{ROOT, transaction::Transactable},
    };

    let mut store = AutomergeDoc::new();
    store.put(ROOT, "doc", 42_i64)?;
    let mut article = Article::default();
    article.options.description = Some("first".into());
    article.put_prop(&mut store, &ROOT, "doc".into())?;
    let (_, id) = store
        .get(ROOT, "doc")?
        .ok_or_else(|| eyre::eyre!("missing doc"))?;
    assert_eq!(Article::load_map(&store, &id)?, article);

    article.options.description = None;
    article.options.name = Some("second".into());
    article.put_prop(&mut store, &ROOT, "doc".into())?;
    assert_eq!(store.get(ROOT, "doc")?.map(|(_, id)| id), Some(id.clone()));
    assert!(store.get(&id, "description")?.is_none());
    assert_eq!(Article::load_map(&store, &id)?, article);
    Ok(())
}

#[test]
fn enum_properties_distinguish_insert_and_update() -> Result<()> {
    use stencila_codec_automerge_trait::{
        AutomergeRead, ListKey, ObjType,
        automerge::{ROOT, transaction::Transactable},
    };
    use stencila_schema::ListOrder;

    let mut store = AutomergeDoc::new();
    let list = store.put_object(ROOT, "orders", ObjType::List)?;
    ListOrder::Ascending.insert_prop(&mut store, &list, 0.into())?;
    ListOrder::Descending.insert_prop(&mut store, &list, 0.into())?;
    ListOrder::Unordered.put_prop(&mut store, &list, 0.into())?;
    assert_eq!(store.length(&list), 2);
    assert_eq!(String::load_prop(&store, &list, 0.into())?, "Unordered");
    assert_eq!(String::load_prop(&store, &list, 1.into())?, "Ascending");
    assert_eq!(
        ListOrder::Unordered.list_key(),
        Some(ListKey::String("Unordered".into()))
    );

    ListOrder::Ascending.insert_prop(&mut store, &ROOT, "order".into())?;
    ListOrder::Descending.put_prop(&mut store, &ROOT, "order".into())?;
    assert_eq!(
        ListOrder::load_prop(&store, &ROOT, "order".into())?,
        ListOrder::Descending
    );
    let error = ListOrder::Descending
        .dump(&mut store)
        .err()
        .ok_or_else(|| eyre::eyre!("unit variant accepted as a map"))?;
    assert!(error.to_string().contains("ListOrder::Descending"));
    Ok(())
}

#[test]
fn union_properties_preserve_list_positions_and_map_identity() -> Result<()> {
    use stencila_codec_automerge_trait::{
        AutomergeRead, ObjType,
        automerge::{ROOT, transaction::Transactable},
    };

    let mut store = AutomergeDoc::new();
    let list = store.put_object(ROOT, "items", ObjType::List)?;
    Node::Integer(42).insert_prop(&mut store, &list, 0.into())?;
    Node::Paragraph(Paragraph::default()).insert_prop(&mut store, &list, 0.into())?;
    let (_, id) = store
        .get(&list, 0)?
        .ok_or_else(|| eyre::eyre!("missing paragraph"))?;
    let updated = Node::Paragraph(Paragraph::new(vec![Inline::Text(Text::from("updated"))]));
    updated.put_prop(&mut store, &list, 0.into())?;
    Node::Paragraph(Paragraph::default()).insert_prop(&mut store, &list, 0.into())?;
    assert_eq!(store.get(&list, 1)?.map(|(_, id)| id), Some(id));
    assert_eq!(Node::load_prop(&store, &list, 1.into())?, updated);
    assert_eq!(i64::load_prop(&store, &list, 2.into())?, 42);
    assert_eq!(store.length(&list), 3);
    Ok(())
}

#[test]
fn mixed_enum_writes_unit_and_payload_variants() -> Result<()> {
    use stencila_codec_automerge_trait::automerge::ROOT;

    #[derive(ToAutomerge)]
    enum Choice {
        Automatic,
        Count(i64),
    }

    let mut store = AutomergeDoc::new();
    Choice::Automatic.insert_prop(&mut store, &ROOT, "choice".into())?;
    assert_eq!(
        String::load_prop(&store, &ROOT, "choice".into())?,
        "Automatic"
    );
    Choice::Count(5).put_prop(&mut store, &ROOT, "choice".into())?;
    assert_eq!(i64::load_prop(&store, &ROOT, "choice".into())?, 5);
    Ok(())
}
