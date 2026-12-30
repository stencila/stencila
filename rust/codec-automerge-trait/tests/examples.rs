//! Tests on examples of Stencila documents

use std::path::PathBuf;

use eyre::Result;
use glob::glob;
use itertools::Itertools;

use pretty_assertions::assert_eq;
use stencila_codec_automerge_trait::{AutomergeDoc, FromAutomerge, ToAutomerge};
use stencila_schema::Node;

/// Test writing/reading examples to/from store
///
/// For each `examples/**/*.json` file, read it from JSON as a `Node`, dump
/// it to an Automerge store, read it back from the store, and finally assert it
/// is equal to the original.
#[test]
#[allow(clippy::print_stderr)]
fn examples() -> Result<()> {
    let pattern = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/conversion")
        .canonicalize()?
        .join("**/*.json");
    let pattern = pattern.to_str().unwrap_or_default();

    let examples = glob(pattern)?.flatten().collect_vec();

    for path in examples {
        let Some(name) = path.file_name() else {
            continue;
        };
        let name = name.to_string_lossy();

        // TODO: Do not skip these examples
        if name == "primitives.json" {
            continue;
        }

        eprintln!("> {name}");

        let (node, _) = stencila_codec_json::from_path(&path, None)?;

        let mut store = AutomergeDoc::default();
        node.dump(&mut store)?;
        let roundtrip = Node::load(&store)?;

        assert_eq!(roundtrip, node)
    }

    Ok(())
}
