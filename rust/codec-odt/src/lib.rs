use std::path::Path;

use stencila_codec::{
    Codec, CodecAvailability, DecodeInfo, DecodeOptions, EncodeInfo, EncodeOptions,
    StructuringOperation, StructuringOptions, async_trait, eyre::Result, stencila_format::Format,
    stencila_schema::Node,
};
use stencila_codec_json::JsonCodec;
use stencila_codec_pandoc::{
    coarse_to_path, pandoc_availability, pandoc_from_format, pandoc_to_format, root_from_pandoc,
    root_to_pandoc,
};
use stencila_node_reconstitute::reconstitute;
use tempfile::NamedTempFile;

mod decode;

fn has_arg(args: &[String], name: &str) -> bool {
    args.iter()
        .any(|arg| arg == name || arg.split_once('=').is_some_and(|(key, _)| key == name))
}

/// A codec for Open Document Format
pub struct OdtCodec;

const PANDOC_FORMAT: &str = "odt";

#[async_trait]
impl Codec for OdtCodec {
    fn name(&self) -> &str {
        "odt"
    }

    fn availability(&self) -> CodecAvailability {
        pandoc_availability()
    }

    fn supports_from_format(&self, format: &Format) -> bool {
        matches!(format, Format::Odt)
    }

    fn supports_to_format(&self, format: &Format) -> bool {
        matches!(format, Format::Odt)
    }

    fn supports_from_string(&self) -> bool {
        false
    }

    fn supports_to_string(&self) -> bool {
        false
    }

    fn structuring_options(&self, _format: &Format) -> StructuringOptions {
        use StructuringOperation::*;
        StructuringOptions::new([All], [RemovePrePrimary, ParagraphsToSentences])
    }

    async fn from_path(
        &self,
        path: &Path,
        options: Option<DecodeOptions>,
    ) -> Result<(Node, Option<Node>, DecodeInfo)> {
        let pandoc = pandoc_from_format("", Some(path), PANDOC_FORMAT, &options).await?;
        let (mut node, mut info) = root_from_pandoc(pandoc, Format::Odt, &options)?;
        if !options
            .as_ref()
            .is_some_and(|opts| has_arg(&opts.tool_args, "--extract-media"))
        {
            decode::embed_images(path, &mut node, &mut info)?;
        }

        // If a cache is specified then use it to reconstitute the node
        let cache = if let Some(cache) = options.and_then(|options| options.cache) {
            let (cache, ..) = JsonCodec.from_path(&cache, None).await?;
            Some(cache)
        } else {
            None
        };
        reconstitute(&mut node, cache);

        Ok((node, None, info))
    }

    async fn to_path(
        &self,
        node: &Node,
        path: &Path,
        options: Option<EncodeOptions>,
    ) -> Result<EncodeInfo> {
        let mut options = options.unwrap_or_default();
        if options.render.is_none() {
            options.render = Some(true);
        }

        // Pandoc receives the document on stdin and cannot infer its directory.
        if !has_arg(&options.tool_args, "--resource-path")
            && let Some(source) = options.from_path.as_deref()
            && let Some(dir) = if source.is_dir() {
                Some(source)
            } else {
                source.parent()
            }
            && !dir.as_os_str().is_empty()
        {
            options
                .tool_args
                .push(format!("--resource-path={}", dir.display()));
        }

        // Pandoc can succeed with missing images. Capture its structured
        // warnings unless the caller already requested a log.
        let log = if has_arg(&options.tool_args, "--log") {
            None
        } else {
            let file = NamedTempFile::new()?;
            options
                .tool_args
                .push(format!("--log={}", file.path().display()));
            Some(file)
        };

        let mut info = if let Node::Article(article) = node
            && article.is_coarse(&Format::Latex)
        {
            coarse_to_path(node, Format::Latex, Format::Odt, path, Some(options)).await?
        } else {
            let options = Some(options);
            let (pandoc, info) = root_to_pandoc(node, Format::Odt, &options)?;
            pandoc_to_format(&pandoc, Some(path), PANDOC_FORMAT, &options).await?;
            info
        };

        if let Some(log) = log {
            let entries: Vec<serde_json::Value> = serde_json::from_reader(log.as_file())?;
            for entry in entries {
                if entry["type"] == "CouldNotFetchResource" {
                    info.losses.add("ImageObject.contentUrl");
                }
            }
        }
        Ok(info)
    }
}
