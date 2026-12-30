//! Binary Automerge conversion for Stencila documents.
//!
//! Codec exports create a fresh document. To retain history across edits, use
//! [`FromAutomerge::read`] and [`ToAutomerge::write`] with the same [`AutomergeDoc`].
//! For in-memory collaboration use [`FromAutomerge::load`] and [`ToAutomerge::dump`].

use std::{borrow::Cow, path::Path};

use stencila_codec::{
    Codec, DecodeInfo, DecodeOptions, EncodeInfo, EncodeOptions, async_trait,
    eyre::{Context, Result, ensure},
    stencila_format::Format,
};
pub use stencila_codec_automerge_trait::{
    AutomergeDoc, AutomergeRead, CommitHash, FromAutomerge, ToAutomerge, automerge, inspect_store,
    load_store,
};
use stencila_node_media::{embed_media, extract_media_with_paths};
use stencila_schema::Node;

/// Convert map-rooted Stencila documents to and from Automerge snapshots.
pub struct AutomergeCodec;

#[async_trait]
impl Codec for AutomergeCodec {
    fn name(&self) -> &str {
        "automerge"
    }

    fn supports_from_format(&self, format: &Format) -> bool {
        matches!(format, Format::Automerge)
    }

    fn supports_to_format(&self, format: &Format) -> bool {
        matches!(format, Format::Automerge)
    }

    fn supports_from_bytes(&self) -> bool {
        true
    }

    fn supports_to_bytes(&self) -> bool {
        true
    }

    fn supports_from_string(&self) -> bool {
        false
    }

    fn supports_to_string(&self) -> bool {
        false
    }

    async fn from_bytes(
        &self,
        bytes: &[u8],
        _options: Option<DecodeOptions>,
    ) -> Result<(Node, DecodeInfo)> {
        ensure!(!bytes.is_empty(), "Empty Automerge document");
        let doc = AutomergeDoc::load(bytes).wrap_err("Unable to load Automerge document")?;
        Ok((Node::load(&doc)?, DecodeInfo::none()))
    }

    async fn to_bytes(
        &self,
        node: &Node,
        options: Option<EncodeOptions>,
    ) -> Result<(Vec<u8>, EncodeInfo)> {
        let mut node = Cow::Borrowed(node);
        let mut info = EncodeInfo::none();
        if let Some(options) = options {
            if let Some(media) = options.extract_media.as_ref() {
                info.assets =
                    extract_media_with_paths(node.to_mut(), options.to_path.as_deref(), media)?;
            } else if options.embed_media == Some(true) {
                embed_media(node.to_mut(), options.from_path.as_deref())?;
            }
        }

        let mut doc = AutomergeDoc::new();
        node.dump(&mut doc).wrap_err_with(|| {
            format!(
                "Unable to encode {} as an Automerge root map",
                node.node_type()
            )
        })?;
        Ok((doc.save(), info))
    }

    // Encode before replacing a file, so failed exports leave the old document intact.
    async fn to_path(
        &self,
        node: &Node,
        path: &Path,
        options: Option<EncodeOptions>,
    ) -> Result<EncodeInfo> {
        let mut options = options.unwrap_or_default();
        options.to_path = Some(path.to_owned());
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        let (bytes, info) = self.to_bytes(node, Some(options)).await?;
        stencila_codec_automerge_trait::save_bytes(path, bytes).await?;
        Ok(info)
    }
}
