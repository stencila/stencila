use std::{collections::HashSet, path::Path};

use stencila_codec::{
    Codec, CodecAvailability, DecodeInfo, DecodeOptions, EncodeInfo, EncodeOptions,
    StructuringOperation, StructuringOptions, async_trait,
    eyre::Result,
    stencila_format::Format,
    stencila_schema::{
        Block, Node, Section, SectionType,
        shortcuts::{h1, p, t},
    },
};
use stencila_codec_json::JsonCodec;
use stencila_codec_pandoc::{
    coarse_to_path, pandoc_availability, pandoc_from_format, pandoc_to_format, root_from_pandoc,
    root_to_pandoc,
};
use stencila_codec_text_trait::to_text;
use stencila_node_reconstitute::reconstitute;
use tempfile::NamedTempFile;

mod decode;

fn has_arg(args: &[String], name: &str) -> bool {
    args.iter()
        .any(|arg| arg == name || arg.split_once('=').is_some_and(|(key, _)| key == name))
}

fn references_section(blocks: &mut [Block]) -> Option<&mut Section> {
    blocks.iter_mut().find_map(|block| {
        let Block::Section(section) = block else {
            return None;
        };
        if section.section_type == Some(SectionType::References) {
            Some(section)
        } else {
            references_section(&mut section.content)
        }
    })
}

/// Fill a bibliography placeholder, preserving authored entries and formatting.
/// Give uncompiled entries a readable label matching the citation fallback.
fn with_references(node: &Node) -> Option<Node> {
    let Node::Article(article) = node else {
        return None;
    };
    if article.references.as_ref()?.is_empty() {
        return None;
    }
    let mut article = article.clone();
    let mut appended = Section {
        section_type: Some(SectionType::References),
        ..Default::default()
    };
    let section = references_section(&mut article.content).unwrap_or(&mut appended);
    if !matches!(section.content.first(), Some(Block::Heading(_))) {
        section.content.insert(0, h1([t("References")]));
    }
    let existing: HashSet<_> = section.content.iter().map(to_text).collect();
    for mut reference in article.references.take()? {
        let content = reference
            .options
            .content
            .take()
            .filter(|items| !items.is_empty())
            .unwrap_or_else(|| {
                let mut text = to_text(&reference);
                if let Some(id) = &reference.id {
                    text = format!("[{id}] {text}");
                }
                vec![t(text)]
            });
        let entry = p(content);
        if !existing.contains(&to_text(&entry)) {
            section.content.push(entry);
        }
    }
    if !appended.content.is_empty() {
        article.content.push(Block::Section(appended));
    }
    Some(Node::Article(article))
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
        let extract_media = options
            .as_ref()
            .is_some_and(|opts| has_arg(&opts.tool_args, "--extract-media"));
        decode::restore(path, &mut node, &mut info, extract_media)?;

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
            let prepared = with_references(node);
            let (pandoc, mut info) =
                root_to_pandoc(prepared.as_ref().unwrap_or(node), Format::Odt, &options)?;
            if prepared.is_some() {
                info.losses.add("Article.references");
            }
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
