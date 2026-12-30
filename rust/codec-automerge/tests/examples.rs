//! Tests on examples of Stencila documents

use std::path::PathBuf;

use eyre::Result;
use glob::glob;

use pretty_assertions::assert_eq;
use stencila_codec::Codec;
use stencila_codec_automerge::AutomergeCodec;

/// Exercise the full binary codec on each conversion example.
#[tokio::test]
async fn examples() -> Result<()> {
    let pattern = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/conversion")
        .canonicalize()?
        .join("**/*.json");
    let pattern = pattern.to_str().unwrap_or_default();

    let examples = glob(pattern)?.collect::<Result<Vec<_>, _>>()?;
    assert!(!examples.is_empty());

    for path in examples {
        let (node, _) = stencila_codec_json::from_path(&path, None)?;

        let (bytes, _) = AutomergeCodec.to_bytes(&node, None).await?;
        let (roundtrip, _) = AutomergeCodec.from_bytes(&bytes, None).await?;
        assert_eq!(roundtrip, node, "{}", path.display());
    }

    Ok(())
}
