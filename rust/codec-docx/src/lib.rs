use std::{io::Write, path::Path};

use rust_embed::RustEmbed;
use tempfile::{NamedTempFile, tempdir};
use tokio::fs::{create_dir_all, write};

use stencila_codec::{
    Codec, CodecAvailability, DecodeInfo, DecodeOptions, EncodeInfo, EncodeOptions,
    StructuringOperation, StructuringOptions, async_trait,
    eyre::{OptionExt, Result},
    references::{append_references_section, has_references_section, populate_references_section},
    stencila_format::Format,
    stencila_schema::{Article, Node, Object, Primitive, strip_non_content},
};
use stencila_codec_json::JsonCodec;
use stencila_codec_pandoc::{
    coarse_to_path, pandoc_availability, pandoc_from_format, pandoc_to_format, root_from_pandoc,
    root_to_pandoc,
};
use stencila_node_media::embed_media;
use stencila_node_reconstitute::reconstitute;
use stencila_version::STENCILA_VERSION;

mod decode;
mod encode;
mod encode_fonts;
mod encode_headers_footers;
mod encode_page_layout;
mod encode_theme;
mod encode_utils;

pub mod preprocess;

#[cfg(test)]
mod tests;

/// A codec for Microsoft Word DOCX
pub struct DocxCodec;

const PANDOC_FORMAT: &str = "docx";
const DEFAULT_TEMPLATE: &str = "default.docx";

#[async_trait]
impl Codec for DocxCodec {
    fn name(&self) -> &str {
        "docx"
    }

    fn availability(&self) -> CodecAvailability {
        pandoc_availability()
    }

    fn supports_from_format(&self, format: &Format) -> bool {
        matches!(format, Format::Docx)
    }

    fn supports_to_format(&self, format: &Format) -> bool {
        matches!(format, Format::Docx)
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
        let mut options = options.unwrap_or_default();

        // Default to extracting media to a temporary directory so that
        // they can be inlined into the decoded document
        let media_dir = tempdir()?;
        if !options.tool_args.join(" ").contains("--extract-media") {
            options
                .tool_args
                .push(format!("--extract-media={}", media_dir.path().display()));
        }

        // Default to preserving track changes (insertions, deletions, comments)
        if !options.tool_args.join(" ").contains("--track-changes") {
            options.tool_args.push("--track-changes=all".to_string());
        }

        let format = options.format.clone().unwrap_or(Format::Docx);
        let cache = options.cache.clone();

        let options = Some(options);
        let pandoc = pandoc_from_format("", Some(path), PANDOC_FORMAT, &options).await?;
        let (mut node, info) = root_from_pandoc(pandoc, format, &options)?;

        // Embed any images
        embed_media(&mut node, Some(media_dir.path()))?;

        let (data, mut properties) = decode::data_and_properties(path)?;

        if let Node::Article(article) = &mut node {
            if let Some(Primitive::String(repository)) = properties.shift_remove("repository") {
                article.options.repository = Some(repository);
            }

            if let Some(Primitive::String(path)) = properties.shift_remove("path") {
                article.options.path = Some(path);
            }

            if let Some(Primitive::String(commit)) = properties.shift_remove("commit") {
                article.options.commit = Some(commit);
            }

            if !properties.is_empty() {
                article.options.extra = Some(Object(properties));
            }
        }

        // If a cache is specified, or embedded in the DOCX, then use it to reconstitute the node
        let cache = if let Some(cache) = cache {
            let (cache, ..) = JsonCodec.from_path(&cache, None).await?;
            Some(cache)
        } else if let Some(cache) = data.get("cache.json") {
            let (cache, ..) = JsonCodec.from_str(cache, None).await?;
            Some(cache)
        } else {
            None
        };
        reconstitute(&mut node, cache.clone());

        // If a unedited version of the document is embedded in the DOCX, then add it to the
        // decoding info
        let unedited = if let Some(unedited) = data.get("unedited.json") {
            let (mut unedited, ..) = JsonCodec.from_str(unedited, None).await?;
            reconstitute(&mut unedited, cache);
            Some(unedited)
        } else {
            None
        };

        Ok((node, unedited, info))
    }

    async fn to_path(
        &self,
        node: &Node,
        path: &Path,
        options: Option<EncodeOptions>,
    ) -> Result<EncodeInfo> {
        let mut options = options.unwrap_or_default();

        // Re-use any encoding options previously set and in `extra`s
        // This may be the case, for example, when saving a DOCX previously
        // rendered, and then saving it again after execution.
        if let Node::Article(Article {
            options: article_options,
            ..
        }) = node
            && let Some(Primitive::Object(previous_options)) = article_options
                .extra
                .as_ref()
                .and_then(|extra| extra.get("encoding"))
        {
            // Reuse the original DOCX for styling unless the caller requested
            // a different template or theme. The output may be a new file.
            if options.template.is_none() && options.theme.is_none() {
                let source = options.from_path.as_deref().unwrap_or(path);
                if Format::from_path(source) == Format::Docx
                    && source
                        .metadata()
                        .is_ok_and(|meta| meta.is_file() && meta.len() > 0)
                {
                    options.template = Some(source.to_owned());
                }
            }

            if options.render.is_none()
                && let Some(Primitive::Boolean(render)) = previous_options.get("render")
            {
                options.render = Some(*render);
            }
            if options.reproducible.is_none()
                && let Some(Primitive::Boolean(reproducible)) = previous_options.get("reproducible")
            {
                options.reproducible = Some(*reproducible);
            }
            if options.highlight.is_none()
                && let Some(Primitive::Boolean(highlight)) = previous_options.get("highlight")
            {
                options.highlight = Some(*highlight);
            }
        }

        // Default to render
        if options.render.is_none() {
            options.render = Some(true);
        }

        let reproducible = options.reproducible.unwrap_or_default();

        // Default to highlighting if reproducible
        if reproducible && options.highlight.is_none() {
            options.highlight = Some(true);
        }

        let use_theme = options.template.is_none();
        if use_theme {
            // Cache the built-in template separately for each Stencila version.
            use stencila_dirs::{DirType, get_app_dir};
            let template = get_app_dir(DirType::Templates, false)?
                .join(STENCILA_VERSION)
                .join(DEFAULT_TEMPLATE);
            if cfg!(debug_assertions) || !template.exists() {
                if let Some(parent) = template.parent() {
                    create_dir_all(parent).await?;
                }
                let file =
                    Templates::get(DEFAULT_TEMPLATE).ok_or_eyre("template does not exist")?;
                write(&template, file.data).await?;
            }
            options.template = Some(template);
        }

        // Append or populate a references section if the article has references
        let node = if let Node::Article(article) = node
            && let Some(references) = &article.references
            && !references.is_empty()
        {
            let mut article = article.clone();
            if has_references_section(&article.content) {
                populate_references_section(&mut article, references);
            } else {
                append_references_section(&mut article, references);
            }
            Node::Article(article)
        } else {
            node.clone()
        };
        let node = &node;

        // Get document variables early for theme resolution
        let document_variables = if let Node::Article(article) = node {
            Some(article.document_variables())
        } else {
            None
        };

        // Get theme early (if no template was specified) to check for options like heading-numbering
        let theme = if use_theme {
            let theme_name = options.theme.clone();
            let theme_path = options
                .from_path
                .clone()
                .or_else(|| Some(path.to_path_buf()));
            stencila_themes::get(theme_name, theme_path).await?
        } else {
            None
        };

        // Check theme options using single-variable lookups (avoids computing all ~1400 variables)
        // These are theme settings, not affected by document_variables overrides
        if let Some(theme) = &theme {
            // Check theme for heading-numbering option and add --number-sections if decimal
            if let Some(serde_json::Value::String(numbering)) =
                theme.computed_variable("heading-numbering")
                && numbering == "decimal"
                && !options.tool_args.contains(&"--number-sections".to_string())
            {
                options.tool_args.push("--number-sections".to_string());
            }

            // Check theme for work-toc option and add --toc/--toc-depth/--toc-title
            // Handle both Bool (CSS `true` parsed as JSON) and String values
            let toc_enabled = match theme.computed_variable("work-toc") {
                Some(serde_json::Value::Bool(true)) => Some(3u8), // true -> default depth 3
                Some(serde_json::Value::String(s)) if s != "none" => {
                    // Parse as number or default to 3 for non-numeric strings
                    Some(s.parse::<u8>().unwrap_or(3))
                }
                Some(serde_json::Value::Number(n)) => {
                    // Numeric value like `--work-toc: 2`
                    n.as_u64().map(|n| n as u8)
                }
                _ => None,
            };

            if let Some(depth) = toc_enabled
                && !options.tool_args.contains(&"--toc".to_string())
            {
                options.tool_args.push("--toc".to_string());

                let depth_arg = format!("--toc-depth={depth}");
                if !options
                    .tool_args
                    .iter()
                    .any(|a| a.starts_with("--toc-depth"))
                {
                    options.tool_args.push(depth_arg);
                }

                // Add TOC title if specified (as metadata variable, not CLI option)
                if let Some(serde_json::Value::String(toc_title)) =
                    theme.computed_variable("work-toc-title")
                {
                    let title_arg = format!("-M toc-title={toc_title}");
                    if !options.tool_args.iter().any(|a| a.contains("toc-title")) {
                        options.tool_args.push(title_arg);
                    }
                }
            }
        }

        let info = 'to_path: {
            let format = options.format.clone().unwrap_or(Format::Docx);
            let options = Some(options.clone());

            // If a "coarse" article then encode directly from that format
            if let Node::Article(article) = node
                && article.is_coarse(&Format::Latex)
            {
                break 'to_path coarse_to_path(node, Format::Latex, Format::Docx, path, options)
                    .await;
            }

            // Delegate to Pandoc
            let (pandoc, info) = root_to_pandoc(node, format.clone(), &options)?;
            pandoc_to_format(
                &pandoc,
                Some(path),
                &[PANDOC_FORMAT, "+native_numbering+styles"].concat(),
                &options,
            )
            .await?;

            Ok(info)
        }?;

        // Add any custom data
        let mut data = Vec::new();
        if reproducible {
            // Store node as JSON so the document can be reconstituted
            let (cache, ..) = JsonCodec
                .to_string(
                    node,
                    Some(EncodeOptions {
                        // Standalone so that schema version is included
                        standalone: Some(true),
                        ..Default::default()
                    }),
                )
                .await?;
            data.push(("cache.json".into(), cache.clone()));

            // Decode the DOCX so that we have a snapshot of the unedited (but reconstituted)
            // version of the root node for rebasing. The cache options require a path to the
            // cache (not the node itself) so write a temporary file.
            let mut temp_file = NamedTempFile::with_suffix("json")?;
            temp_file.write_all(cache.as_bytes())?;
            let (mut unedited, ..) = DocxCodec
                .from_path(
                    path,
                    Some(DecodeOptions {
                        cache: Some(temp_file.path().into()),
                        ..Default::default()
                    }),
                )
                .await?;

            // Do avoid unnecessary duplication of data, that will be in the cache, remove
            // non-content properties that are not needed when reconstituted
            strip_non_content(&mut unedited);

            // Embed the unedited file into the document
            let (unedited, ..) = JsonCodec
                .to_string(
                    &unedited,
                    Some(EncodeOptions {
                        // Standalone so that schema version is included
                        standalone: Some(true),
                        ..Default::default()
                    }),
                )
                .await?;
            data.push(("unedited.json".into(), unedited));
        }

        // Collect custom properties
        let mut properties = vec![("generator".into(), format!("Stencila {STENCILA_VERSION}"))];

        // Store encoding options excluding those that are not used and which may
        // have local paths in them
        if let Ok(encoding) = serde_json::to_string(&EncodeOptions {
            format: options.format,
            render: options.render,
            reproducible: options.reproducible,
            highlight: options.highlight,
            ..Default::default()
        }) {
            properties.push(("encoding".into(), encoding));
        }

        // Collect article-specific properties
        if let Node::Article(article) = node {
            if let Some(repository) = &article.options.repository {
                properties.push(("repository".into(), repository.clone()));
            }

            if let Some(path) = &article.options.path {
                properties.push(("path".into(), path.clone()));
            }

            if let Some(commit) = &article.options.commit {
                properties.push(("commit".into(), commit.clone()));
            }

            if let Some(extra) = &article.options.extra {
                for (name, value) in extra.iter() {
                    let name = name.as_str();
                    // A decoded document can still carry the previous export's metadata.
                    if matches!(
                        name,
                        "generator" | "encoding" | "repository" | "path" | "commit"
                    ) {
                        continue;
                    }
                    // Keep plain text readable in Word, but quote strings that
                    // would otherwise be decoded as another JSON value.
                    let value = match value {
                        Primitive::String(text)
                            if serde_json::from_str::<Primitive>(text).is_err() =>
                        {
                            text.clone()
                        }
                        _ => serde_json::to_string(value)?,
                    };
                    properties.push((name.into(), value));
                }
            }
        }

        // Apply custom data, properties and theme to the generated DOCX file
        encode::apply(path, data, properties, theme, document_variables).await?;

        Ok(info)
    }
}

/// Extract custom properties from a DOCX file
///
/// This is useful for reading embedded metadata like `path`, `repository`,
/// and `commit` properties that are embedded in DOCX files created by Stencila.
///
/// Returns a tuple of (custom_data, custom_properties).
pub fn extract_properties(
    path: &Path,
) -> Result<(
    indexmap::IndexMap<String, String>,
    indexmap::IndexMap<String, Primitive>,
)> {
    decode::data_and_properties(path)
}

#[derive(RustEmbed)]
#[folder = "$CARGO_MANIFEST_DIR/templates"]
struct Templates;
