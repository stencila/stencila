use std::{
    collections::{BTreeMap, HashMap},
    fs::read_to_string,
};

use eyre::{Ok, Result, bail};
use glob::glob;
use itertools::Itertools;
use serde::Serialize;

use insta::assert_yaml_snapshot;
use pretty_assertions::assert_eq;
use stencila_codec::{Codec, DecodeOptions, stencila_format::Format};
use stencila_codec_markdown::MarkdownCodec;
use stencila_node_strip::{StripScope, StripTargets, strip};
use stencila_schema::{
    Article, Author, AuthorRole, AuthorRoleName, Block, Claim, CodeChunk, Figure, Inline, Node,
    NodeId, NodePath, NodeProperty, NodeSlot, Paragraph, Patch, PatchContext, PatchNode, PatchOp,
    PatchValue, Person, Primitive, ResearchObjectRelation, ResearchObjectRelationKind,
    SoftwareApplication, Strong, Text, TextOp, TimeUnit, authorship, diff, merge, patch,
    shortcuts::{art, p, sec, t},
};

/// An individual fixture
#[derive(Debug, Serialize)]
struct Fixture {
    /// The old node read from the fixture file
    old: Node,

    /// The new node read from the fixture file
    new: Node,

    /// The result of merging `new` into `old`
    merged: Node,

    /// The operations required to go from `old` to `merged`
    ops: Vec<(NodePath, PatchOp)>,
}

/// A summary of all the fixtures in this test
/// This is snap shotted so we can catch changes in key metrics
#[derive(Debug, Serialize)]
struct Summary {
    /// The number of operations for each fixture to go from old to new
    ops_count: BTreeMap<String, usize>,

    /// The total number of operations across all fixtures
    ops_total: usize,
}

/// Snapshot tests of the `MergeNode::diff` method
#[cfg(not(target_os = "windows"))]
#[tokio::test]
#[allow(clippy::print_stderr)]
async fn fixtures() -> Result<()> {
    let mut ops_count = BTreeMap::new();
    let mut ops_total = 0;
    for path in glob("tests/fixtures/*.smd")?.flatten() {
        eprintln!("{}", path.display());

        let Some(name) = path.file_stem() else {
            continue;
        };
        let name = name.to_string_lossy().to_string();

        // Read in the fixture and split into old and new Stencila Markdown
        let content = read_to_string(path)?;
        let mut parts = content.splitn(2, "===\n").map(String::from);
        let (old, new) = (
            parts.next().unwrap_or_default(),
            parts.next().unwrap_or_default(),
        );

        // Decode the old and new Stencila Markdown into nodes
        let options = Some(DecodeOptions {
            format: Some(Format::Smd),
            ..Default::default()
        });
        let codec = MarkdownCodec {};
        let (mut old, ..) = codec.from_str(&old, options.clone()).await?;
        let (new, ..) = codec.from_str(&new, options).await?;

        // Apply authorship to old
        let alice = AuthorRole::person(
            Person {
                given_names: Some(vec!["Alice".to_string()]),
                ..Default::default()
            },
            AuthorRoleName::Importer,
        );
        stencila_schema::authorship(&mut old, vec![alice])?;

        // Calculate the ops
        let bob = AuthorRole::person(
            Person {
                given_names: Some(vec!["Bob".to_string()]),
                ..Default::default()
            },
            AuthorRoleName::Writer,
        );
        let patch = diff(&old, &new, Some(Format::Smd), Some(vec![bob]))?;
        ops_count.insert(name.clone(), patch.ops.len());
        ops_total += patch.ops.len();

        // Apply ops
        let mut merged = old.clone();
        stencila_schema::patch(&mut merged, patch.clone())?;

        // Assert that, when authors are stripped from both,
        // `merged` is the same as `new`
        let strip_targets = StripTargets::scope(StripScope::Authors);
        let mut merged_strip = merged.clone();
        strip(&mut merged_strip, strip_targets.clone());
        let mut new_strip = new.clone();
        strip(&mut new_strip, strip_targets);
        assert_eq!(merged_strip, new_strip, "{name}\n{patch:#?}");

        // Snapshot the fixture. Strip timestamp for deterministic snapshots
        strip(&mut merged, StripTargets::scope(StripScope::Timestamps));
        assert_yaml_snapshot!(
            name,
            Fixture {
                old,
                new,
                ops: patch.ops,
                merged
            }
        );
    }

    // Snapshot summary
    assert_yaml_snapshot!(
        "summary",
        Summary {
            ops_count,
            ops_total
        }
    );

    Ok(())
}

/// Do a diff and get the ops
pub fn diff_ops<T: PatchNode>(old: &T, new: &T) -> Result<Vec<(NodePath, PatchOp)>> {
    Ok(diff(old, new, Some(Format::Markdown), None)?.ops)
}

/// Patch a node with an anonymous author role
fn patch_anon<T: PatchNode + std::fmt::Debug>(
    old: &mut T,
    ops: Vec<(NodePath, PatchOp)>,
) -> Result<()> {
    patch(
        old,
        Patch {
            ops,
            authors: Some(vec![AuthorRole::anon(AuthorRoleName::Writer)]),
            ..Default::default()
        },
    )
}

#[test]
fn atoms() -> Result<()> {
    // Boolean

    assert_eq!(diff_ops(&true, &true)?, vec![]);

    let mut old = true;
    let new = false;
    let ops = diff_ops(&old, &new)?;
    assert_eq!(ops, vec![(NodePath::new(), PatchOp::Set(new.to_value()?))]);
    patch_anon(&mut old, ops)?;
    assert_eq!(old, new);

    // Integer

    assert_eq!(diff_ops(&1_i64, &1_i64)?, vec![]);

    let mut old = 1_i64;
    let new = 2_i64;
    let ops = diff_ops(&old, &new)?;
    assert_eq!(ops, vec![(NodePath::new(), PatchOp::Set(new.to_value()?))]);
    patch_anon(&mut old, ops)?;
    assert_eq!(old, new);

    // Number

    assert_eq!(diff_ops(&1_f64, &1_f64)?, vec![]);

    let mut old = 1_f64;
    let new = 2_f64;
    let ops = diff_ops(&old, &new)?;
    assert_eq!(ops, vec![(NodePath::new(), PatchOp::Set(new.to_value()?))]);
    patch_anon(&mut old, ops)?;
    assert_eq!(old, new);

    // String

    assert_eq!(
        diff_ops(&String::from("abc"), &String::from("abc"))?,
        vec![]
    );

    let mut old = String::from("abc");
    let new = String::from("bcd");
    let ops = diff_ops(&old, &new)?;
    assert_eq!(ops, vec![(NodePath::new(), PatchOp::Set(new.to_value()?))]);
    patch_anon(&mut old, ops)?;
    assert_eq!(old, new);

    Ok(())
}

#[test]
fn editable_text() -> Result<()> {
    assert_eq!(diff_ops(&Text::from("abc"), &Text::from("abc"))?, vec![]);

    let mut old = Text::from("abc");
    let new = Text::from("bcad");
    let ops = diff_ops(&old, &new)?;
    assert_eq!(
        ops,
        vec![(
            NodeProperty::Value.into(),
            PatchOp::Apply(vec![
                TextOp::Delete(0..1),
                TextOp::Insert(2, "ad".to_string())
            ])
        )]
    );
    patch_anon(&mut old, ops)?;
    assert_eq!(old, new);

    let mut old = Text::from("height in feet");
    let new = Text::from("height in metres");
    let ops = diff_ops(&old, &new)?;
    assert_eq!(
        ops,
        vec![(
            NodeProperty::Value.into(),
            PatchOp::Apply(vec![
                TextOp::Replace(10..11, "m".to_string()),
                TextOp::Insert(12, "tr".to_string()),
                TextOp::Replace(15..16, "s".to_string())
            ])
        )]
    );
    patch_anon(&mut old, ops)?;
    assert_eq!(old, new);

    Ok(())
}

#[test]
fn vecs() -> Result<()> {
    // No ops: Both empty
    let mut old: Vec<i32> = vec![];
    let new = vec![];
    let ops = diff_ops(&old, &new)?;
    assert_eq!(ops, vec![]);
    patch_anon(&mut old, ops)?;
    assert_eq!(old, new);

    // Change: same size, all different
    let mut old = vec![1, 2];
    let new = vec![3, 4];
    let ops = diff_ops(&old, &new)?;
    assert_eq!(
        ops,
        vec![
            (
                NodePath::from([NodeSlot::Index(0)]),
                PatchOp::Set(3.to_value()?)
            ),
            (
                NodePath::from([NodeSlot::Index(1)]),
                PatchOp::Set(4.to_value()?)
            )
        ]
    );
    patch_anon(&mut old, ops)?;
    assert_eq!(old, new);

    Ok(())
}

#[test]
fn vec_push() -> Result<()> {
    // Push: Old empty, new only has one
    let mut old = vec![];
    let new = vec![1];
    let ops = diff_ops(&old, &new)?;
    assert_eq!(ops, vec![(NodePath::new(), PatchOp::Push(1.to_value()?))]);
    patch_anon(&mut old, ops)?;
    assert_eq!(old, new);

    // Push: adding one
    let mut old = vec![1];
    let new = vec![1, 2];
    let ops = diff_ops(&old, &new)?;
    assert_eq!(ops, vec![(NodePath::new(), PatchOp::Push(2.to_value()?))]);
    patch_anon(&mut old, ops)?;
    assert_eq!(old, new);

    Ok(())
}

#[test]
fn vec_append() -> Result<()> {
    // Append: Old empty, new has more than one
    let mut old = vec![];
    let new = vec![1, 2, 3];
    let ops = diff_ops(&old, &new)?;
    assert_eq!(
        ops,
        vec![(
            NodePath::new(),
            PatchOp::Append(vec![1.to_value()?, 2.to_value()?, 3.to_value()?])
        )]
    );
    patch_anon(&mut old, ops)?;
    assert_eq!(old, new);

    // Append: adding more than one
    let mut old = vec![1];
    let new = vec![1, 2, 3];
    let ops = diff_ops(&old, &new)?;
    assert_eq!(
        ops,
        vec![(
            NodePath::new(),
            PatchOp::Append(vec![2.to_value()?, 3.to_value()?])
        )]
    );
    patch_anon(&mut old, ops)?;
    assert_eq!(old, new);

    Ok(())
}

#[test]
fn vec_insert() -> Result<()> {
    // Insert
    let mut old = vec![1, 3];
    let new = vec![0, 1, 2, 3, 4, 5];
    let ops = diff_ops(&old, &new)?;
    assert_eq!(
        ops,
        vec![(
            NodePath::new(),
            PatchOp::Insert(vec![
                (0, 0.to_value()?),
                (2, 2.to_value()?),
                (4, 4.to_value()?),
                (5, 5.to_value()?)
            ])
        )]
    );
    patch_anon(&mut old, ops)?;
    assert_eq!(old, new);

    Ok(())
}

#[test]
fn vecs_remove() -> Result<()> {
    // Clear: New empty
    let mut old = vec![1, 2, 3];
    let new = vec![];
    let ops = diff_ops(&old, &new)?;
    assert_eq!(ops, vec![(NodePath::new(), PatchOp::Clear)]);
    patch_anon(&mut old, ops)?;
    assert_eq!(old, new);

    // Remove: all different
    let mut old = vec![1, 2, 3, 4, 5, 6, 7];
    let new = vec![1, 3, 7];
    let ops = diff_ops(&old, &new)?;
    assert_eq!(
        ops,
        vec![(NodePath::new(), PatchOp::Remove(vec![1, 3, 4, 5]))]
    );
    patch_anon(&mut old, ops)?;
    assert_eq!(old, new);

    // Remove: some same
    let mut old = vec![1, 1, 2, 2, 2, 3, 3, 4, 5, 5];
    let new = vec![1, 2, 3, 3, 4, 5];
    let ops = diff_ops(&old, &new)?;
    assert_eq!(
        ops,
        vec![(NodePath::new(), PatchOp::Remove(vec![1, 3, 4, 9]))]
    );
    patch_anon(&mut old, ops)?;
    assert_eq!(old, new);

    Ok(())
}

#[test]
fn vec_copy() -> Result<()> {
    // Copy forward
    let mut old = vec![1, 2, 3];
    let new = vec![1, 1, 2, 1, 3];
    let ops = diff_ops(&old, &new)?;
    assert_eq!(
        ops,
        vec![(
            NodePath::new(),
            PatchOp::Copy(HashMap::from([(0, vec![1, 3])]))
        )]
    );
    patch_anon(&mut old, ops)?;
    assert_eq!(old, new);

    // Copy back
    let mut old = vec![1, 2, 3];
    let new = vec![1, 3, 2, 3, 3];
    let ops = diff_ops(&old, &new)?;
    assert_eq!(
        ops,
        vec![(
            NodePath::new(),
            PatchOp::Copy(HashMap::from([(2, vec![1, 4])]))
        )]
    );
    patch_anon(&mut old, ops)?;
    assert_eq!(old, new);

    // Copy forward and back
    let mut old = vec![1, 2, 3, 4];
    let new = vec![1, 4, 2, 3, 4, 1];
    let ops = diff_ops(&old, &new)?;
    assert_eq!(
        ops,
        vec![(
            NodePath::new(),
            PatchOp::Copy(HashMap::from([(0, vec![5]), (3, vec![1])]))
        )]
    );
    patch_anon(&mut old, ops)?;
    assert_eq!(old, new);

    Ok(())
}

#[test]
fn vec_move() -> Result<()> {
    let mut old = vec![1, 2, 3];
    let new = vec![3, 2, 1];
    let ops = diff_ops(&old, &new)?;
    assert_eq!(
        ops,
        vec![(NodePath::new(), PatchOp::Move(vec![(0, 2), (1, 0)]))]
    );
    patch_anon(&mut old, ops)?;
    assert_eq!(old, new);

    Ok(())
}

fn p_id(id: &str, text: &str) -> Block {
    let mut paragraph = Paragraph::new(vec![t(text)]);
    paragraph.id = Some(id.to_string());
    Block::Paragraph(paragraph)
}

fn id_path(index: usize) -> NodePath {
    NodePath::from([
        NodeSlot::Property(NodeProperty::Content),
        NodeSlot::Index(index),
        NodeSlot::Property(NodeProperty::Id),
    ])
}

fn block_node_id(node: &Node, index: usize) -> Result<Option<NodeId>> {
    let Node::Article(article) = node else {
        bail!("Expected article")
    };
    Ok(article.content.get(index).and_then(Block::node_id))
}

#[test]
fn vec_id_alignment_preserves_idless_exact_match() -> Result<()> {
    let no_id = Paragraph::new(vec![t("same")]);
    let same_no_id = Paragraph::new(vec![t("same")]);

    let mut context = PatchContext::default();
    assert_eq!(no_id.alignment(&same_no_id, &mut context)?, 1.0);

    let mut with_id = Paragraph::new(vec![t("same")]);
    with_id.id = Some("para-a".to_string());

    let mut context = PatchContext::default();
    let one_sided = no_id.alignment(&with_id, &mut context)?;
    assert!(one_sided < no_id.maximum_similarity());
    assert!(one_sided > no_id.minimum_similarity());

    Ok(())
}

#[test]
fn vec_ids() -> Result<()> {
    let mut old = art([p_id("para-a", "same"), p_id("para-b", "same")]);
    let new = art([p_id("para-b", "same"), p_id("para-a", "same")]);
    let ops = diff_ops(&old, &new)?;
    assert_eq!(
        ops,
        vec![(
            NodePath::from(NodeProperty::Content),
            PatchOp::Move(vec![(0, 1)])
        )]
    );
    patch_anon(&mut old, ops)?;
    let Node::Article(article) = &old else {
        bail!("Expected article")
    };
    let ids = article
        .content
        .iter()
        .map(|block| match block {
            Block::Paragraph(paragraph) => paragraph.id.as_deref(),
            _ => None,
        })
        .collect_vec();
    assert_eq!(ids, vec![Some("para-b"), Some("para-a")]);

    Ok(())
}

#[test]
fn vec_id_added_without_content_change() -> Result<()> {
    let mut old = art([p([t("same")])]);
    let new = art([p_id("para-a", "same")]);

    let ops = diff_ops(&old, &new)?;
    assert_eq!(
        ops,
        vec![(
            id_path(0),
            PatchOp::Set(PatchValue::String("para-a".to_string()))
        )]
    );
    patch_anon(&mut old, ops)?;
    strip(&mut old, StripTargets::scope(StripScope::Authors));
    assert_eq!(old, new);

    Ok(())
}

#[test]
fn vec_id_removed_without_content_change() -> Result<()> {
    let mut old = art([p_id("para-a", "same")]);
    let new = art([p([t("same")])]);

    let ops = diff_ops(&old, &new)?;
    assert_eq!(ops, vec![(id_path(0), PatchOp::Set(PatchValue::None))]);
    patch_anon(&mut old, ops)?;
    strip(&mut old, StripTargets::scope(StripScope::Authors));
    assert_eq!(old, new);

    Ok(())
}

#[test]
fn vec_id_changed_without_content_change() -> Result<()> {
    let mut old = art([p_id("para-a", "same")]);
    let new = art([p_id("para-b", "same")]);

    let ops = diff_ops(&old, &new)?;
    assert_eq!(
        ops,
        vec![(
            id_path(0),
            PatchOp::Set(PatchValue::String("para-b".to_string()))
        )]
    );
    patch_anon(&mut old, ops)?;
    strip(&mut old, StripTargets::scope(StripScope::Authors));
    assert_eq!(old, new);

    Ok(())
}

#[test]
fn vec_id_added_to_duplicate_content() -> Result<()> {
    let mut old = art([p([t("same")]), p([t("same")])]);
    let first_node_id = block_node_id(&old, 0)?;
    let new = art([p_id("para-a", "same"), p([t("same")])]);

    let ops = diff_ops(&old, &new)?;
    assert_eq!(
        ops,
        vec![(
            id_path(0),
            PatchOp::Set(PatchValue::String("para-a".to_string()))
        )]
    );
    patch_anon(&mut old, ops)?;
    assert_eq!(block_node_id(&old, 0)?, first_node_id);
    strip(&mut old, StripTargets::scope(StripScope::Authors));
    assert_eq!(old, new);

    Ok(())
}

#[test]
fn vec_id_match_beats_one_sided_id_change() -> Result<()> {
    let mut old = art([p_id("para-a", "same"), p_id("para-b", "same")]);
    let node_a_id = block_node_id(&old, 0)?;
    let new = art([p([t("same")]), p_id("para-a", "same")]);

    let ops = diff_ops(&old, &new)?;
    assert!(
        ops.iter()
            .any(|(path, op)| path == &NodePath::from(NodeProperty::Content)
                && matches!(op, PatchOp::Move(..)))
    );
    patch_anon(&mut old, ops)?;
    assert_eq!(block_node_id(&old, 1)?, node_a_id);
    strip(&mut old, StripTargets::scope(StripScope::Authors));
    assert_eq!(old, new);

    Ok(())
}

#[test]
fn vec_id_content_change() -> Result<()> {
    let mut old = art([p_id("para-a", "old")]);
    let new = art([p_id("para-a", "new")]);

    let ops = diff_ops(&old, &new)?;
    assert!(!ops.is_empty());
    patch_anon(&mut old, ops)?;
    strip(&mut old, StripTargets::scope(StripScope::Authors));
    assert_eq!(old, new);

    Ok(())
}

#[test]
fn vec_id_copy_after_insert_with_content_change() -> Result<()> {
    let mut old = art([p_id("para-a", "old")]);
    let new = art([
        p([t("inserted")]),
        p_id("para-a", "old"),
        p_id("para-a", "new"),
    ]);

    let ops = diff_ops(&old, &new)?;
    patch_anon(&mut old, ops)?;
    strip(&mut old, StripTargets::scope(StripScope::Authors));
    assert_eq!(old, new);

    Ok(())
}

#[test]
fn vec_id_move_and_content_change() -> Result<()> {
    let mut old = art([p_id("para-a", "same a"), p_id("para-b", "old b")]);
    let new = art([p_id("para-b", "new b"), p_id("para-a", "same a")]);

    let ops = diff_ops(&old, &new)?;
    let content_path = NodePath::from(NodeProperty::Content);
    assert!(
        ops.iter()
            .any(|(path, op)| path == &content_path && matches!(op, PatchOp::Move(..)))
    );
    patch_anon(&mut old, ops)?;
    strip(&mut old, StripTargets::scope(StripScope::Authors));
    assert_eq!(old, new);

    Ok(())
}

#[test]
fn vec_section() -> Result<()> {
    // This is a regression test for a bug found during testing
    let mut old = art([sec([p([t("para1")])])]);
    let new = art([sec([p([t("para1")]), p([t("para2")])])]);
    let ops = diff_ops(&old, &new)?;
    assert!(matches!(ops[0].1, PatchOp::Push(..)));
    patch_anon(&mut old, ops)?;
    strip(&mut old, StripTargets::scope(StripScope::Authors));
    assert_eq!(old, new);

    Ok(())
}

#[test]
fn enums() -> Result<()> {
    // Equal variants and values: no ops

    let node = Node::Article(Article::default());
    assert_eq!(diff_ops(&node, &node)?, vec![]);

    let block = Block::Paragraph(Paragraph::default());
    assert_eq!(diff_ops(&block, &block)?, vec![]);

    let inline = Inline::Text(Text::default());
    assert_eq!(diff_ops(&inline, &inline)?, vec![]);

    let primitive = Primitive::Integer(1);
    assert_eq!(diff_ops(&primitive, &primitive)?, vec![]);

    let time_unit = TimeUnit::Millisecond;
    assert_eq!(diff_ops(&time_unit, &time_unit)?, vec![]);

    // Different variants: single replace op at root

    let node1 = Node::Article(Article::default());
    let node2 = Node::Integer(1);
    assert_eq!(
        diff_ops(&node1, &node2)?,
        vec![(NodePath::new(), PatchOp::Set(PatchValue::Node(node2)))]
    );

    let block1 = Block::Paragraph(Paragraph::default());
    let block2 = Block::Figure(Figure::default());
    assert_eq!(
        diff_ops(&block1, &block2)?,
        vec![(NodePath::new(), PatchOp::Set(PatchValue::Block(block2)))]
    );

    let inline1 = Inline::Text(Text::default());
    let inline2 = Inline::Strong(Strong::default());
    assert_eq!(
        diff_ops(&inline1, &inline2)?,
        vec![(NodePath::new(), PatchOp::Set(PatchValue::Inline(inline2)))]
    );

    let primitive1 = Primitive::Integer(1);
    let primitive2 = Primitive::String(String::new());
    assert_eq!(
        diff_ops(&primitive1, &primitive2)?,
        vec![(NodePath::new(), PatchOp::Set(primitive2.to_value()?))]
    );

    let time_unit1 = TimeUnit::Day;
    let time_unit2 = TimeUnit::Month;
    assert_eq!(
        diff_ops(&time_unit1, &time_unit2)?,
        vec![(NodePath::new(), PatchOp::Set(time_unit2.to_value()?))]
    );

    // Same variants, different values: ops depend differences
    use NodeSlot::*;

    let node1 = art([]);
    let node2 = art([p([t("para1")])]);
    assert_eq!(
        diff_ops(&node1, &node2)?,
        vec![(
            NodePath::from([Property(NodeProperty::Content)]),
            PatchOp::Push(PatchValue::Block(p([t("para1")])))
        )]
    );

    Ok(())
}

/// Test `merge` when the `authors` arg is supplied (new node has
/// no existing authors)
#[test]
fn merge_with_authors() -> Result<()> {
    let alice = AuthorRole::person(
        Person {
            given_names: Some(vec!["Alice".to_string()]),
            ..Default::default()
        },
        AuthorRoleName::Writer,
    );
    let bob = AuthorRole::person(
        Person {
            given_names: Some(vec!["Bob".to_string()]),
            ..Default::default()
        },
        AuthorRoleName::Writer,
    );
    let carol = AuthorRole::person(
        Person {
            given_names: Some(vec!["Carol".to_string()]),
            ..Default::default()
        },
        AuthorRoleName::Writer,
    );
    let _hal = AuthorRole::software(
        SoftwareApplication {
            name: "Hal".to_string(),
            ..Default::default()
        },
        AuthorRoleName::Writer,
    );

    let strip_targets = StripTargets::scope(StripScope::Timestamps);

    // For code chunk, and any thing else with authors, authorship is recorded
    // at that level.
    let mut chunk = CodeChunk::new("a".into());
    authorship(&mut chunk, vec![alice.clone()])?;

    // Update text for alice
    merge(
        &mut chunk,
        &CodeChunk::new("abc".into()),
        Some(Format::Smd),
        Some(vec![alice.clone()]),
    )?;
    strip(&mut chunk, strip_targets.clone());
    assert_eq!(chunk.code, "abc");
    assert_eq!(chunk.authors, Some(vec![Author::AuthorRole(alice.clone())]));

    // Append by bob
    merge(
        &mut chunk,
        &CodeChunk::new("abcd".into()),
        Some(Format::Smd),
        Some(vec![bob.clone()]),
    )?;
    strip(&mut chunk, strip_targets.clone());
    assert_eq!(chunk.code, "abcd");
    assert_eq!(
        chunk.authors,
        Some(vec![
            Author::AuthorRole(alice.clone()),
            Author::AuthorRole(bob.clone())
        ])
    );

    // Insert by bob
    merge(
        &mut chunk,
        &CodeChunk::new("abxcd".into()),
        Some(Format::Smd),
        Some(vec![bob.clone()]),
    )?;
    strip(&mut chunk, strip_targets.clone());
    assert_eq!(chunk.code, "abxcd");
    assert_eq!(
        chunk.authors,
        Some(vec![
            Author::AuthorRole(alice.clone()),
            Author::AuthorRole(bob.clone())
        ])
    );

    // Delete by carol
    merge(
        &mut chunk,
        &CodeChunk::new("ad".into()),
        Some(Format::Smd),
        Some(vec![carol.clone()]),
    )?;
    strip(&mut chunk, strip_targets.clone());
    assert_eq!(chunk.code, "ad");
    assert_eq!(
        chunk.authors,
        Some(vec![
            Author::AuthorRole(alice.clone()),
            Author::AuthorRole(bob.clone()),
            Author::AuthorRole(carol.clone())
        ])
    );

    // Insert by carol
    merge(
        &mut chunk,
        &CodeChunk::new("and".into()),
        Some(Format::Smd),
        Some(vec![carol.clone()]),
    )?;
    strip(&mut chunk, strip_targets.clone());
    assert_eq!(chunk.code, "and");
    assert_eq!(
        chunk.authors,
        Some(vec![
            Author::AuthorRole(alice.clone()),
            Author::AuthorRole(bob.clone()),
            Author::AuthorRole(carol.clone())
        ])
    );

    // Edit by bob
    merge(
        &mut chunk,
        &CodeChunk::new("ant".into()),
        None,
        Some(vec![bob.clone()]),
    )?;
    assert_eq!(chunk.code, "ant");

    Ok(())
}

/// Test that when two nodes with existing authorship are merged,
/// that the authorship of both is retained
#[test]
fn merge_no_authors() -> Result<()> {
    let alice = AuthorRole::person(
        Person {
            given_names: Some(vec!["Alice".to_string()]),
            ..Default::default()
        },
        AuthorRoleName::Writer,
    );
    let bob = AuthorRole::person(
        Person {
            given_names: Some(vec!["Bob".to_string()]),
            ..Default::default()
        },
        AuthorRoleName::Writer,
    );
    let hal = AuthorRole::software(
        SoftwareApplication {
            name: "Hal".to_string(),
            ..Default::default()
        },
        AuthorRoleName::Generator,
    );
    let carol = AuthorRole::person(
        Person {
            given_names: Some(vec!["Carol".to_string()]),
            ..Default::default()
        },
        AuthorRoleName::Accepter,
    );

    let mut one = Paragraph::new(vec![t("one")]);
    authorship(&mut one, vec![alice.clone(), bob.clone()])?;

    let mut two = Paragraph::new(vec![t("one two")]);
    authorship(&mut two, vec![hal.clone(), carol.clone()])?;

    merge(&mut one, &two, None, Some(vec![hal.clone(), carol.clone()]))?;

    // All authors should be in authors of merged content
    assert_eq!(
        one.authors
            .into_iter()
            .flatten()
            .map(|author| match author {
                Author::AuthorRole(role) => {
                    // Need to reset last modified (which is set in merge)
                    Author::AuthorRole(AuthorRole {
                        last_modified: None,
                        ..role
                    })
                }
                _ => author,
            })
            .collect_vec(),
        vec![
            Author::AuthorRole(alice),
            Author::AuthorRole(bob),
            Author::AuthorRole(hal),
            Author::AuthorRole(carol)
        ]
    );

    Ok(())
}

/// Test that authorship is set
#[test]
fn authorship_on_nodes() -> Result<()> {
    let alice = AuthorRole::person(
        Person {
            given_names: Some(vec!["Alice".to_string()]),
            ..Default::default()
        },
        AuthorRoleName::Writer,
    );
    let authors = vec![alice.clone()];

    let mut para = Paragraph::new(vec![t("abc")]);
    authorship(&mut para, authors.clone())?;

    // Authors set OK?
    assert_eq!(para.authors, Some(vec![Author::AuthorRole(alice.clone())]));

    Ok(())
}

/// Test that expected formats are supported for simple content
/// This checks that patching of Paragraph.content and Text.value
/// are supported for these formats.
#[test]
fn formats_supported() -> Result<()> {
    for format in [
        Format::Json,
        Format::Yaml,
        Format::Markdown,
        Format::Smd,
        Format::Qmd,
        Format::Myst,
        Format::Ipynb,
        Format::Latex,
        Format::Lexical,
        Format::Koenig,
        Format::Tiptap,
    ] {
        let mut p1 = p([t("Hello!")]);
        let p2 = p([t("Hello world")]);

        merge(&mut p1, &p2, Some(format.clone()), None)?;
        strip(&mut p1, StripTargets::scope(StripScope::Authors));

        assert_eq!(p1, p2, "Failed for format: {}", format);
    }

    Ok(())
}

/// Test that `ResearchObject.relations` is patchable from the formats that
/// can author relations (including Tiptap) but not from other formats
#[test]
fn relations_format_gating() -> Result<()> {
    let old = || Claim::new(vec![p([t("Claim text.")])]);

    let mut new = old();
    new.relations = Some(vec![ResearchObjectRelation::new(
        ResearchObjectRelationKind::SupportedBy,
        "#e1".to_string(),
    )]);

    for format in [Format::Tiptap, Format::Qmd, Format::Smd, Format::Myst] {
        let mut merged = old();
        merge(&mut merged, &new, Some(format.clone()), None)?;
        assert_eq!(
            merged.relations, new.relations,
            "expected relations merged for format: {format}"
        );
    }

    // A format from which relations are not patchable should leave them unchanged
    let mut merged = old();
    merge(&mut merged, &new, Some(Format::Koenig), None)?;
    assert_eq!(merged.relations, None);

    Ok(())
}

#[test]
fn flattened_option_paths_preserve_indices() -> Result<()> {
    let mut article = Article::default();
    article.options.alternate_names = Some(vec!["old".into()]);
    let mut context = PatchContext::default();
    let path = |index| {
        NodePath::from([
            NodeSlot::Property(NodeProperty::AlternateNames),
            NodeSlot::Index(index),
        ])
    };
    let set = || PatchOp::Set(PatchValue::String("new".into()));
    article.apply(&mut path(0), set(), &mut context)?;
    assert_eq!(article.options.alternate_names, Some(vec!["new".into()]));
    assert!(context.path().is_empty());
    assert!(article.apply(&mut path(2), set(), &mut context).is_err());
    assert!(context.path().is_empty());
    Ok(())
}

#[test]
fn target_node_in_flattened_options() -> Result<()> {
    let mut article = Article::default();
    let text = Text::new("before".into());
    let id = text.node_id();
    article.options.archive = Some(vec![Node::Text(text)]);
    patch(
        &mut article,
        Patch {
            node_id: Some(id),
            ops: vec![(
                NodeProperty::Value.into(),
                PatchOp::Set(PatchValue::String("after".into())),
            )],
            ..Default::default()
        },
    )?;
    assert!(
        matches!(article.options.archive.as_deref(), Some([Node::Text(text)]) if text.value == "after")
    );
    Ok(())
}

#[test]
fn required_id_alignment() -> Result<()> {
    let mut a = stencila_schema::GraphNode::new(String::new(), Box::new(Node::Integer(1)));
    let mut b = a.clone();
    b.id = "x".into();
    let mut context = PatchContext::default();
    assert_eq!(a.similarity(&b, &mut context)?, 1.0);
    assert!(a.alignment(&b, &mut context)? < 1.0);
    assert!(!a.alignment_is_identity(&b, &mut context)?);
    a.id = "x".into();
    b.node = Box::new(Node::Integer(2));
    assert!(a.alignment_is_identity(&b, &mut context)?);
    assert_eq!(a.alignment(&b, &mut context)?, 1.0);
    Ok(())
}

#[test]
fn vec_mixed_edits_round_trip() -> Result<()> {
    // Exercise all pairs of short sequences, including repeated values, moves
    // across insertions, and copies whose sources are displaced by other copies.
    let sequences = (0..=4)
        .flat_map(|len| (0..len).map(|_| 0..3).multi_cartesian_product())
        .collect_vec();
    for old in &sequences {
        for new in &sequences {
            let mut actual = old.clone();
            patch(&mut actual, diff(old, new, None, None)?)?;
            assert_eq!(&actual, new, "starting from {old:?}");
        }
    }
    Ok(())
}

#[test]
fn vec_copy_uses_original_indices() -> Result<()> {
    let mut items = vec![1, 2, 3, 4];
    let copies = HashMap::from([(1, vec![0, 5]), (3, vec![1, 4])]);
    patch_anon(&mut items, vec![(NodePath::new(), PatchOp::Copy(copies))])?;
    assert_eq!(items, vec![2, 4, 1, 2, 4, 2, 3, 4]);
    Ok(())
}

#[test]
fn vec_invalid_edits_return_errors() -> Result<()> {
    let value = 3_i32.to_value()?;
    for op in [
        PatchOp::Insert(vec![(3, value.clone())]),
        PatchOp::Replace(vec![(2, value.clone())]),
        PatchOp::Move(vec![(2, 0)]),
        PatchOp::Move(vec![(0, 2)]),
        PatchOp::Copy(HashMap::from([(2, vec![0])])),
        PatchOp::Wrap((0..3, value.clone(), NodeProperty::Content)),
        PatchOp::Append(vec![value, PatchValue::String("invalid".into())]),
    ] {
        let mut items = vec![1, 2];
        assert!(patch_anon(&mut items, vec![(NodePath::new(), op)]).is_err());
        assert_eq!(items, vec![1, 2]);
    }
    Ok(())
}

#[test]
fn vec_wrap_nested_range() -> Result<()> {
    let mut article = art([p([t("a")]), p([t("b")]), p([t("c")])]);
    let wrap = PatchOp::Wrap((
        1..3,
        sec(Vec::<Block>::new()).to_value()?,
        NodeProperty::Content,
    ));
    patch_anon(&mut article, vec![(NodeProperty::Content.into(), wrap)])?;
    strip(&mut article, StripTargets::scope(StripScope::Authors));
    assert_eq!(article, art([p([t("a")]), sec([p([t("b")]), p([t("c")])])]));
    Ok(())
}
