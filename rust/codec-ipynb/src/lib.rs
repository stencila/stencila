use std::{collections::HashMap, str::FromStr};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use nbformat::{
    Notebook, parse_notebook, serialize_notebook, upgrade_legacy_notebook, upgrade_v3_notebook,
    v4::{
        Author as NotebookAuthor, Cell, CellId, CellMetadata, ErrorOutput, Metadata,
        MultilineString, Notebook as NotebookV4, Output,
    },
};
use serde_json::{Map, Value, json};

use stencila_codec::{
    Codec, DecodeInfo, DecodeOptions, EncodeInfo, EncodeOptions, Losses, NodeId, async_trait,
    eyre::{Result, bail, eyre},
    lost_options_of,
    stencila_format::Format,
    stencila_schema::{
        Article, Author, Block, CodeChunk, CodeChunkOptions, ExecutionMessage, ImageObject, Inline,
        LabelType, MessageLevel, Node, Person, RawBlock, VisitorMut, WalkControl,
    },
};

mod media;
use media::{image_data, image_data_uri, node_from_media, node_to_output};

#[cfg(test)]
mod tests;

/// A codec for Jupyter Notebooks
pub struct IpynbCodec;

#[async_trait]
impl Codec for IpynbCodec {
    fn name(&self) -> &str {
        "ipynb"
    }

    fn supports_from_format(&self, format: &Format) -> bool {
        matches!(format, Format::Ipynb)
    }

    fn supports_to_format(&self, format: &Format) -> bool {
        matches!(format, Format::Ipynb)
    }

    async fn from_str(
        &self,
        json: &str,
        _options: Option<DecodeOptions>,
    ) -> Result<(Node, DecodeInfo)> {
        let notebook = parse_notebook(json)?;

        let (node, losses) = node_from_notebook(notebook)?;

        let info = DecodeInfo {
            losses,
            ..Default::default()
        };

        Ok((node, info))
    }

    async fn to_string(
        &self,
        node: &Node,
        _options: Option<EncodeOptions>,
    ) -> Result<(String, EncodeInfo)> {
        let (notebook, losses) = node_to_notebook(node)?;

        let json = serialize_notebook(&notebook)?;

        let info = EncodeInfo {
            losses,
            ..Default::default()
        };

        Ok((json, info))
    }
}

/// Convert a Jupyter [`Notebook`] to a Stencila [`Node`]
fn node_from_notebook(notebook: Notebook) -> Result<(Node, Losses)> {
    let notebook = match notebook {
        Notebook::V4(nb) => nb,
        Notebook::V4QuirksMode(nb) => nb.repair(),
        Notebook::V3(nb) => upgrade_v3_notebook(nb).map_err(|error| eyre!(error))?,
        Notebook::Legacy(nb) => upgrade_legacy_notebook(nb).map_err(|error| eyre!(error))?,
        _ => bail!("Unsupported notebook format"),
    };

    let mut losses = Losses::default();
    if notebook.metadata.kernelspec.is_some() || notebook.metadata.language_info.is_some() {
        losses.add("Notebook.kernelMetadata");
    }
    if notebook
        .metadata
        .additional
        .keys()
        .any(|key| key != "stencila")
    {
        losses.add("Notebook.metadata");
    }
    let lang = notebook
        .metadata
        .kernelspec
        .and_then(|spec| spec.language)
        .or_else(|| notebook.metadata.language_info.map(|info| info.name));

    let mut content = Vec::new();
    for cell in notebook.cells {
        let meta = cell.metadata();
        if meta.tags.is_some()
            || meta.name.is_some()
            || meta.collapsed.is_some()
            || meta.scrolled.is_some()
            || meta.deletable.is_some()
            || meta.editable.is_some()
            || meta.jupyter.is_some()
            || meta.execution.is_some()
            || meta
                .additional
                .keys()
                .any(|key| !matches!(key.as_str(), "stencila" | "vscode"))
        {
            losses.add("Cell.metadata");
        }
        match cell {
            Cell::Markdown {
                source,
                attachments,
                ..
            } => content.append(&mut blocks_from_markdown_cell(
                source,
                attachments,
                &mut losses,
            )?),

            Cell::Code {
                source,
                outputs,
                metadata,
                execution_count,
                ..
            } => content.push(code_chunk_from_code_cell(
                source,
                outputs,
                metadata,
                execution_count,
                lang.clone(),
                &mut losses,
            )),

            Cell::Raw {
                source, metadata, ..
            } => content.push(raw_block_from_raw_cell(source, metadata)),
        }
    }

    let authors = notebook.metadata.authors.and_then(|authors| {
        let authors: Vec<Author> = authors
            .into_iter()
            .filter_map(|author| {
                if !author.additional.is_empty() {
                    losses.add("Author.metadata");
                }
                match Person::from_str(&author.name) {
                    Ok(person) => Some(Author::Person(person)),
                    Err(_) => {
                        losses.add("Notebook.authors");
                        None
                    }
                }
            })
            .collect();

        (!authors.is_empty()).then_some(authors)
    });

    // Get any Stencila metadata
    let mut id = None;
    if let Some(stencila) = notebook.metadata.additional.get("stencila") {
        id = stencila
            .get("id")
            .and_then(|id| id.as_str())
            .map(String::from);
    };

    let node = Node::Article(Article {
        content,
        authors,
        id,
        ..Default::default()
    });

    Ok((node, losses))
}

/// Convert a Stencila [`Node`] to a Jupyter [`Notebook`]
fn node_to_notebook(node: &Node) -> Result<(Notebook, Losses)> {
    let Node::Article(article) = node else {
        bail!("Unable to encode a `{node}` as a notebook")
    };

    let mut losses = lost_options_of!(
        "Article",
        article,
        title,
        references,
        date_published,
        doi,
        frontmatter,
        execution_mode,
        work_type
    );
    if article.r#abstract.is_some() {
        losses.add("Article.abstract");
    }
    if *article.options != Default::default()
        && let Value::Object(options) = serde_json::to_value(&article.options)?
    {
        for key in options.keys() {
            losses.add_named_prop("Article", key);
        }
    }
    let mut cells = Vec::new();
    let mut attachments = Map::new();
    let mut md = String::new();
    let mut node_id = None;

    for block in &article.content {
        match block {
            Block::CodeChunk(..) | Block::RawBlock(..) => {
                let cell = match block {
                    Block::CodeChunk(code_chunk) => {
                        code_chunk_to_code_cell(code_chunk, &mut losses)?
                    }
                    Block::RawBlock(raw_block) => {
                        losses.merge(lost_options_of!(
                            "RawBlock",
                            raw_block,
                            id,
                            compilation_digest,
                            compilation_messages,
                            css,
                            authors
                        ));
                        raw_block_to_raw_cell(raw_block)?
                    }
                    _ => unreachable!(),
                };
                if !md.is_empty() {
                    cells.push(Cell::Markdown {
                        id: node_id_to_cell_id(node_id.unwrap_or_else(NodeId::null))?,
                        source: vec![md.clone()],
                        metadata: cell_metadata_default(),
                        attachments: (!attachments.is_empty())
                            .then(|| Value::Object(std::mem::take(&mut attachments))),
                    });
                    md.clear();
                    node_id = None;
                }
                cells.push(cell);
            }
            block => {
                // MyST emits only the contents of a styled block.
                if matches!(block, Block::StyledBlock(_)) {
                    losses.add("StyledBlock.code");
                }
                let mut copy = block.clone();
                Images(|image: &mut ImageObject| attach_image(image, &mut attachments))
                    .walk(&mut copy);
                let (block_md, info) = stencila_codec_markdown::encode(
                    // Treat as an article so that footnotes are encoded
                    &Node::Article(Article::new(vec![copy])),
                    Some(EncodeOptions {
                        format: Some(Format::Myst),
                        ..Default::default()
                    }),
                )?;
                losses.merge(info.losses);

                if !md.is_empty() {
                    md.push('\n');
                }
                md += &block_md;

                node_id = block.node_id()
            }
        }
    }

    if !md.is_empty() {
        cells.push(Cell::Markdown {
            id: node_id_to_cell_id(node_id.unwrap_or_else(NodeId::null))?,
            source: vec![md],
            metadata: cell_metadata_default(),
            attachments: (!attachments.is_empty())
                .then(|| Value::Object(std::mem::take(&mut attachments))),
        });
    }

    let authors = article
        .authors
        .iter()
        .flatten()
        .filter_map(|author| match author {
            Author::Person(person) => Some(NotebookAuthor {
                name: person.as_string(),
                additional: HashMap::new(),
            }),
            _ => {
                losses.add("Article.authors");
                None
            }
        })
        .collect::<Vec<_>>();
    let authors = (!authors.is_empty()).then_some(authors);

    // Create a Stencila metadata object
    let mut stencila = HashMap::new();
    if let Some(id) = &article.id {
        stencila.insert("id", json!(id));
    }
    let stencila = serde_json::to_value(stencila)?;

    let metadata = Metadata {
        kernelspec: None,
        language_info: None,
        authors,
        additional: HashMap::from([("stencila".to_string(), stencila)]),
    };

    let notebook = Notebook::V4(NotebookV4 {
        cells,
        metadata,
        nbformat: 4,
        nbformat_minor: 5,
    });

    Ok((notebook, losses))
}

/// Convert a Jupyter Markdown cell to Stencila [`Block`]s
fn blocks_from_markdown_cell(
    source: Vec<String>,
    attachments: Option<Value>,
    losses: &mut Losses,
) -> Result<Vec<Block>> {
    let md = source.join("");

    let (Node::Article(Article { mut content, .. }), info) = stencila_codec_markdown::decode(
        &md,
        Some(DecodeOptions {
            format: Some(Format::Myst),
            ..Default::default()
        }),
    )?
    else {
        bail!("Expected an Article")
    };

    losses.merge(info.losses);
    let mut used = std::collections::HashSet::new();
    Images(|image: &mut ImageObject| {
        let Some(name) = image.content_url.strip_prefix("attachment:") else {
            return;
        };
        let Some(bundle) = attachments
            .as_ref()
            .and_then(|map| map.get(name))
            .and_then(Value::as_object)
        else {
            losses.add("MarkdownCell.missingAttachment");
            return;
        };
        let Some((mime, payload)) = bundle
            .iter()
            .filter(|(mime, _)| mime.starts_with("image/"))
            .min_by_key(|(mime, _)| (media::media_priority(mime), *mime))
        else {
            return;
        };
        let value = match payload {
            Value::String(value) => value.clone(),
            Value::Array(lines) => lines.iter().filter_map(Value::as_str).collect(),
            _ => return,
        };
        if bundle.len() > 1 {
            losses.add("Attachment.alternativeRepresentations");
        }
        used.insert(name.to_owned());
        image.options.name = Some(name.to_owned());
        image.media_type = Some(mime.clone());
        image.content_url = image_data_uri(mime, &value);
    })
    .walk(&mut content);
    if let Some(Value::Object(map)) = attachments {
        for _ in map.keys().filter(|name| !used.contains(*name)) {
            losses.add("MarkdownCell.attachments");
        }
    }
    Ok(content)
}

/// Convert a Jupyter code cell to a Stencila [`CodeChunk`]
fn code_chunk_from_code_cell(
    source: Vec<String>,
    outputs: Vec<Output>,
    metadata: CellMetadata,
    execution_count: Option<i32>,
    mut programming_language: Option<String>,
    losses: &mut Losses,
) -> Block {
    let mut nodes = Vec::new();
    let mut messages = Vec::new();
    for output in outputs {
        if !messages.is_empty()
            && !matches!(&output, Output::Error(_))
            && !matches!(&output, Output::Stream { name, .. } if name == "stderr")
        {
            losses.add("Output.order");
        }
        match output {
            Output::ExecuteResult(result) => {
                if !result.metadata.is_empty() {
                    losses.add("Output.metadata");
                }
                nodes.push(node_from_media(result.data, losses));
            }
            Output::DisplayData(data) => {
                losses.add("Output.displayData");
                if !data.metadata.is_empty() {
                    losses.add("Output.metadata");
                }
                nodes.push(node_from_media(data.data, losses));
            }
            Output::Stream { name, text } => match name.as_str() {
                "stderr" => messages.push(execution_message_from_stream(text)),
                _ => {
                    losses.add("Output.stream");
                    nodes.push(node_from_multiline_string(text))
                }
            },
            Output::Error(error) => messages.push(execution_message_from_error_output(error)),
        }
    }

    let mut label_type = None;
    let mut label = None;
    let mut caption = None;

    if let Some(meta) = metadata
        .additional
        .get("stencila")
        .and_then(|value| value.as_object())
    {
        if let Some(language) = meta.get("programmingLanguage").and_then(Value::as_str) {
            programming_language = Some(language.to_owned());
        }
        label_type = meta
            .get("labelType")
            .and_then(|value| value.as_str())
            .and_then(|value| LabelType::try_from(value).ok());
        label = meta
            .get("label")
            .and_then(|value| value.as_str())
            .map(String::from);
        if let Some(md) = meta.get("caption").and_then(|value| value.as_str()) {
            match stencila_codec_markdown::decode(md, None) {
                Ok((Node::Article(article), info)) => {
                    losses.merge(info.losses);
                    caption = Some(article.content);
                }
                _ => losses.add("CodeChunk.caption"),
            }
        }
    }

    if let Some(meta) = metadata
        .additional
        .get("vscode")
        .and_then(|value| value.as_object())
        && let Some(language) = meta.get("languageId").and_then(Value::as_str)
    {
        programming_language = Some(language.to_owned());
    }

    Block::CodeChunk(CodeChunk {
        code: source.concat().into(),
        programming_language,
        label_type,
        label_automatically: label.is_some().then_some(false),
        label,
        caption,
        outputs: (!nodes.is_empty()).then_some(nodes),
        options: Box::new(CodeChunkOptions {
            execution_count: execution_count.map(|count| count as i64),
            execution_messages: (!messages.is_empty()).then_some(messages),
            ..Default::default()
        }),
        ..Default::default()
    })
}

/// Convert a Stencila [`CodeChunk`] to a Jupyter code cell
fn code_chunk_to_code_cell(code_chunk: &CodeChunk, losses: &mut Losses) -> Result<Cell> {
    losses.merge(lost_options_of!(
        "CodeChunk",
        code_chunk,
        id,
        execution_mode,
        execution_bounds,
        is_echoed,
        is_hidden,
        authors,
        overlay,
        id_automatically
    ));
    losses.merge(lost_options_of!(
        "CodeChunk",
        code_chunk.options,
        compilation_digest,
        compilation_messages,
        execution_digest,
        execution_tags,
        execution_required,
        execution_status,
        execution_instance,
        execution_ended,
        execution_duration,
        execution_bounded,
        overlay_compiled,
        overlay_compilation_digest,
        overlay_compilation_messages,
        execution_pure
    ));
    let mut stencila = serde_json::Map::new();
    let mut vscode = serde_json::Map::new();
    if let Some(value) = &code_chunk.programming_language {
        stencila.insert("programmingLanguage".into(), json!(value));
        vscode.insert("languageId".into(), json!(value));
    }
    if let Some(value) = &code_chunk.label_type {
        stencila.insert("labelType".into(), json!(value));
    }
    if let Some(value) = &code_chunk.label {
        stencila.insert("label".into(), json!(value));
    }
    if let Some(blocks) = &code_chunk.caption {
        let (md, info) = stencila_codec_markdown::encode(
            &Node::Article(Article::new(blocks.clone())),
            Some(EncodeOptions {
                format: Some(Format::Markdown),
                ..Default::default()
            }),
        )?;
        losses.merge(info.losses);
        stencila.insert("caption".into(), json!(md));
    }

    let additional = if stencila.is_empty() && vscode.is_empty() {
        HashMap::new()
    } else {
        HashMap::from([
            ("stencila".into(), Value::Object(stencila)),
            ("vscode".into(), Value::Object(vscode)),
        ])
    };

    let metadata = CellMetadata {
        additional,
        ..cell_metadata_default()
    };

    let execution_count = code_chunk
        .options
        .execution_count
        .map(i32::try_from)
        .transpose()?;
    let result_count = usize::try_from(execution_count.unwrap_or_default())?;

    let outputs = code_chunk
        .outputs
        .iter()
        .flatten()
        .map(|output| node_to_output(output, result_count))
        .chain(
            code_chunk
                .options
                .execution_messages
                .iter()
                .flatten()
                .map(output_from_message),
        )
        .collect();

    Ok(Cell::Code {
        id: node_id_to_cell_id(code_chunk.node_id())?,
        metadata,
        execution_count,
        source: vec![code_chunk.code.to_string()],
        outputs,
    })
}

/// Convert a Jupyter code cell stream output to a Stencila [`Node`]
fn node_from_multiline_string(text: MultilineString) -> Node {
    Node::String(text.0)
}

/// Convert a Jupyter code cell stream output to a Stencila [`ExecutionMessage`]
fn execution_message_from_stream(text: MultilineString) -> ExecutionMessage {
    ExecutionMessage {
        level: MessageLevel::Warning,
        message: text.0,
        ..Default::default()
    }
}

/// Convert a Jupyter code cell [`ErrorOutput`] to a Stencila [`ExecutionMessage`]
fn execution_message_from_error_output(error: ErrorOutput) -> ExecutionMessage {
    ExecutionMessage {
        level: MessageLevel::Exception,
        message: error.evalue,
        error_type: (!error.ename.is_empty()).then_some(error.ename),
        stack_trace: (!error.traceback.is_empty()).then(|| error.traceback.join("\n")),
        ..Default::default()
    }
}

fn output_from_message(message: &ExecutionMessage) -> Output {
    match message.level {
        MessageLevel::Error | MessageLevel::Exception => Output::Error(ErrorOutput {
            ename: message.error_type.clone().unwrap_or_default(),
            evalue: message.message.clone(),
            traceback: message
                .stack_trace
                .as_deref()
                .map(|trace| trace.split('\n').map(String::from).collect())
                .unwrap_or_default(),
        }),
        _ => Output::Stream {
            name: "stderr".into(),
            text: MultilineString(message.message.clone()),
        },
    }
}

/// Convert a Jupyter raw block to a Stencila [`RawBlock`]
fn raw_block_from_raw_cell(source: Vec<String>, metadata: CellMetadata) -> Block {
    Block::RawBlock(RawBlock {
        content: source.concat().into(),
        format: metadata.format.unwrap_or_default(),
        ..Default::default()
    })
}

/// Convert a Stencila [`RawBlock`] to a Jupyter raw block
fn raw_block_to_raw_cell(raw_block: &RawBlock) -> Result<Cell> {
    Ok(Cell::Raw {
        id: node_id_to_cell_id(raw_block.node_id())?,
        source: vec![raw_block.content.to_string()],
        metadata: CellMetadata {
            format: Some(raw_block.format.clone()),
            ..cell_metadata_default()
        },
    })
}

/// Convert a Stencila [`NodeId`] to a Jupyter [`CellId`]
fn node_id_to_cell_id(node_id: NodeId) -> Result<CellId> {
    CellId::new(&node_id.to_string()).map_err(|error| eyre!(error))
}

/// Create a default Jupyter [`CellMetadata`]
fn cell_metadata_default() -> CellMetadata {
    CellMetadata {
        id: None,
        collapsed: None,
        scrolled: None,
        deletable: None,
        editable: None,
        format: None,
        name: None,
        tags: None,
        jupyter: None,
        execution: None,
        additional: HashMap::new(),
    }
}

/// Visit parsed image destinations without rewriting code or literal Markdown.
struct Images<F>(F);

impl<F: FnMut(&mut ImageObject)> VisitorMut for Images<F> {
    fn visit_block(&mut self, block: &mut Block) -> WalkControl {
        if let Block::ImageObject(image) = block {
            (self.0)(image);
        }
        WalkControl::Continue
    }

    fn visit_inline(&mut self, inline: &mut Inline) -> WalkControl {
        if let Inline::ImageObject(image) = inline {
            (self.0)(image);
        }
        WalkControl::Continue
    }
}

fn attach_image(image: &mut ImageObject, attachments: &mut Map<String, Value>) {
    let Some((mime, payload)) = image_data(&image.content_url) else {
        return;
    };
    if !mime.starts_with("image/") {
        return;
    }
    let bundle = if mime == "image/svg+xml" {
        let Some(svg) = STANDARD
            .decode(payload)
            .ok()
            .and_then(|bytes| String::from_utf8(bytes).ok())
        else {
            return;
        };
        json!({ mime: svg })
    } else {
        json!({ mime: payload })
    };
    let original = image
        .options
        .name
        .clone()
        .unwrap_or_else(|| image.node_id().to_string());
    let mut name = original.clone();
    // Adjacent Markdown cells may use the same name for different images.
    let mut suffix = 1;
    while attachments
        .get(&name)
        .is_some_and(|existing| *existing != bundle)
    {
        name = format!("{suffix}-{original}");
        suffix += 1;
    }
    image.content_url = format!("attachment:{name}");
    attachments.insert(name, bundle);
}
