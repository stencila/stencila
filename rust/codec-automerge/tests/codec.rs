use eyre::Result;
use stencila_codec::{Codec, stencila_format::Format};
use stencila_codec_automerge::{AutomergeCodec, AutomergeDoc, FromAutomerge, ToAutomerge};
use stencila_schema::{
    Node,
    shortcuts::{art, p, t},
};

#[test]
fn binary_format() -> Result<()> {
    let format = Format::Automerge;
    assert_eq!(format.extension(), "automerge");
    assert_eq!(Format::from_media_type(format.media_type())?, format);
    assert!(AutomergeCodec.supports_from_bytes() && AutomergeCodec.supports_to_bytes());
    assert!(!AutomergeCodec.supports_from_string() && !AutomergeCodec.supports_to_string());
    Ok(())
}

#[tokio::test]
async fn snapshot_and_incremental_writes_interoperate() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("nested/doc.automerge");
    let original = art([p([t("First")])]);
    AutomergeCodec.to_path(&original, &path, None).await?;
    let (mut doc, mut loaded) = Node::read(&path).await?;
    assert_eq!(loaded, original);
    let heads = doc.get_heads();
    let Node::Article(article) = &mut loaded else {
        eyre::bail!("Expected an article")
    };
    article.content.push(p([t("Second")]));
    let change = loaded.write(&mut doc, &path, "append paragraph").await?;

    let bytes = tokio::fs::read(&path).await?;
    let mut saved = AutomergeDoc::load(&bytes)?;
    assert_eq!(saved.get_heads(), [change]);
    assert_eq!(saved.get_changes(&heads).len(), 1);
    assert_eq!(Node::load(&saved.fork_at(&heads)?)?, original);
    let (decoded, info) = AutomergeCodec.from_bytes(&bytes, None).await?;
    assert!(info.losses.is_empty());
    assert_eq!(decoded, loaded);
    Ok(())
}

#[tokio::test]
async fn rejects_invalid_bytes_and_preserves_file_on_invalid_root() -> Result<()> {
    assert!(AutomergeCodec.from_bytes(&[], None).await.is_err());
    assert!(
        AutomergeCodec
            .from_bytes(b"not an Automerge file", None)
            .await
            .is_err()
    );
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("doc.automerge");
    let original = art([p([t("Original")])]);
    AutomergeCodec.to_path(&original, &path, None).await?;
    let bytes = tokio::fs::read(&path).await?;
    assert!(
        AutomergeCodec
            .to_path(&Node::Integer(1), &path, None)
            .await
            .is_err()
    );
    assert_eq!(tokio::fs::read(&path).await?, bytes);
    Ok(())
}

/// Saved by the original storage implementation before the codec migration.
#[tokio::test]
async fn decodes_existing_document() -> Result<()> {
    let (node, _) = AutomergeCodec
        .from_bytes(include_bytes!("fixtures/legacy.automerge"), None)
        .await?;
    assert_eq!(node, art([p([t("Before migration")])]));
    Ok(())
}
