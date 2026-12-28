use std::path::Path;

use stencila_node_media::extract_media_with_paths;
use tokio::fs::{create_dir_all, write};

use stencila_codec::{
    Codec, CodecAvailability, DecodeInfo, DecodeOptions, EncodeInfo, EncodeOptions, async_trait,
    eyre::{Result, bail},
    stencila_format::Format,
    stencila_schema::{Block, Node},
};
use stencila_codec_pandoc::{pandoc_availability, pandoc_to_format, root_to_pandoc};

use crate::{decode::decode, encode::encode};

mod decode;
mod encode;
mod fine;
mod scan;

/// A codec for LaTeX
pub struct LatexCodec;

#[async_trait]
impl Codec for LatexCodec {
    fn name(&self) -> &str {
        "latex"
    }

    fn availability(&self) -> CodecAvailability {
        pandoc_availability()
    }

    fn supports_from_format(&self, format: &Format) -> bool {
        matches!(format, Format::Latex | Format::Tex)
    }

    fn supports_to_format(&self, format: &Format) -> bool {
        matches!(format, Format::Latex | Format::Tex)
    }

    async fn from_str(
        &self,
        latex: &str,
        options: Option<DecodeOptions>,
    ) -> Result<(Node, DecodeInfo)> {
        decode(latex, options).await
    }

    async fn to_string(
        &self,
        node: &Node,
        options: Option<EncodeOptions>,
    ) -> Result<(String, EncodeInfo)> {
        let mut options = options.unwrap_or_default();
        let format = options.format.clone().unwrap_or(Format::Latex);

        if !matches!(options.tool.as_deref(), None | Some("pandoc")) {
            bail!("Tool is not supported")
        }

        // Both writers require file paths for embedded media. Extract once
        // before choosing a writer and report the same assets for either.
        let mut copy;
        let (node, assets) = if let Some(media) = &options.extract_media {
            copy = node.clone();
            let assets = extract_media_with_paths(&mut copy, options.to_path.as_deref(), media)?;
            (&copy, assets)
        } else {
            (node, Vec::new())
        };

        let (latex, mut info) = if options.tool.is_none() {
            encode(node, options)?
        } else {
            options.tool_args.push("--listings".into());
            if options.standalone.unwrap_or_default() {
                options.tool_args.push("--standalone".into());
                // Pandoc otherwise disables section numbering in its template,
                // leaving references to labelled headings without a number.
                if let Node::Article(article) = node
                    && article.content.iter().any(
                        |block| matches!(block, Block::Heading(heading) if heading.id.is_some()),
                    )
                    && !options
                        .tool_args
                        .iter()
                        .any(|arg| arg == "-N" || arg.starts_with("--number-sections"))
                {
                    options.tool_args.push("--number-sections".into());
                }
            }
            let options = Some(options);

            let (pandoc, info) = root_to_pandoc(node, format, &options)?;
            let output = pandoc_to_format(&pandoc, None, "latex", &options).await?;

            (output, info)
        };
        info.assets.extend(assets);
        Ok((latex, info))
    }

    async fn to_path(
        &self,
        node: &Node,
        path: &Path,
        options: Option<EncodeOptions>,
    ) -> Result<EncodeInfo> {
        let mut options = options.unwrap_or_default();
        if options.embed_media.unwrap_or_default() {
            bail!("Embedded media are not supported with LaTeX");
        }
        if options.standalone.is_none() {
            options.standalone = Some(true);
        }
        if options.extract_media.is_none() {
            options.extract_media = Some(path.with_extension("media"));
        }
        options.to_path = Some(path.to_path_buf());

        let (latex, info) = self.to_string(node, Some(options)).await?;

        if let Some(parent) = path.parent() {
            create_dir_all(parent).await?;
        }
        write(path, latex).await?;

        Ok(info)
    }
}
