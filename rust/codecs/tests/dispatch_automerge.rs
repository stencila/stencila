use stencila_codec::{
    CodecDirection, DecodeOptions,
    eyre::Result,
    stencila_format::Format,
    stencila_schema::shortcuts::{art, p, t},
};

#[tokio::test]
async fn automerge_file_roundtrip_through_registry() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("document.automerge");
    let format = Format::from_path(&path);
    assert_eq!(format, Format::Automerge);
    assert!(format.is_binary());
    assert!(format.is_lossless());
    assert!(stencila_codecs::keeps_media_references(&format));
    for direction in [CodecDirection::Encode, CodecDirection::Decode] {
        let codec = stencila_codecs::get(None, Some(&format), Some(direction))?;
        assert_eq!(codec.name(), "automerge");
    }

    let node = art([p([t("Hello from Automerge")])]);
    assert!(stencila_codecs::to_path(&node, &path, None).await?);
    let decoded = stencila_codecs::from_path(
        &path,
        Some(DecodeOptions {
            reproducible: Some(false),
            ..Default::default()
        }),
    )
    .await?;
    assert_eq!(decoded, node);
    Ok(())
}

#[tokio::test]
async fn converts_markdown_through_automerge_to_json() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let source = dir.path().join("source.smd");
    let snapshot = dir.path().join("snapshot.automerge");
    let output = dir.path().join("output.json");
    tokio::fs::write(&source, "Hello from Automerge\n").await?;
    for (input, output) in [(&source, &snapshot), (&snapshot, &output)] {
        stencila_codecs::convert(
            Some(input),
            Some(output),
            Some(DecodeOptions {
                reproducible: Some(false),
                ..Default::default()
            }),
            None,
        )
        .await?;
    }
    let json: serde_json::Value = serde_json::from_slice(&tokio::fs::read(output).await?)?;
    assert_eq!(json["type"], "Article");
    assert_eq!(
        json["content"][0]["content"][0]["value"],
        "Hello from Automerge"
    );
    Ok(())
}
