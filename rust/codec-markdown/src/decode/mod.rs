use std::{collections::HashMap, mem, ops::Range, sync::LazyLock};

use indexmap::IndexMap;
use markdown::{
    ParseOptions,
    mdast::{self, Root},
    to_mdast,
    unist::Position,
};
use regex::Regex;
use std::str::FromStr;
use winnow::{Parser, stream::LocatingSlice as Located};

use stencila_codec::{
    DecodeInfo, DecodeOptions, Losses, Mapping,
    eyre::{Result, eyre},
    stencila_format::Format,
    stencila_schema::{
        Article, Author, Block, Comment, CommentOptions, DateTime, Inline, Node, NodeId, NodeType,
        Null, VisitorMut, WalkControl,
    },
};

use self::{
    blocks::mds_to_blocks,
    inlines::mds_to_inlines,
    shared::{attrs, node_to_option_datetime},
};

mod blocks;
mod check;
mod frontmatter;
mod inlines;
mod shared;

pub use frontmatter::frontmatter as decode_frontmatter;

/// Decode a Markdown string to a Stencila Schema [`Node`]
pub fn decode(content: &str, options: Option<DecodeOptions>) -> Result<(Node, DecodeInfo)> {
    let format = options
        .as_ref()
        .and_then(|options| options.format.clone())
        .unwrap_or(Format::Smd); // Default to Stencila Markdown

    let node_type = options.as_ref().and_then(|options| options.node_type);

    // Check the content and return early if any messages and in strict mode
    let messages = check::check(content, &format);
    if !messages.is_empty() {
        let strict = options
            .and_then(|options| options.strict)
            .unwrap_or_default();
        if strict {
            return Ok((
                Node::Null(Null),
                DecodeInfo {
                    messages,
                    ..Default::default()
                },
            ));
        }
    }

    // Do any necessary pre-processing of Markdown
    let mut offsets = Offsets::default();
    let md = match format {
        Format::Myst => preprocess_myst(content, &mut offsets),
        _ => preprocess_with_offsets(content, &mut offsets),
    };

    // Extract comment definitions before MDAST parsing
    let mut comments = Offsets::default();
    let (md, comment_definitions) = if matches!(format, Format::Smd) {
        extract_comment_definitions(&md, &mut comments)
    } else {
        (md, IndexMap::new())
    };

    // Parse Markdown to a MDAST root node and get its children
    let (children, position) =
        match to_mdast(&md, &parse_options(&format)).map_err(|error| eyre!(error))? {
            mdast::Node::Root(mdast::Root { children, position }) => (children, position),
            _ => (Vec::new(), None),
        };

    // Transform MDAST to blocks
    let mut context = Context::new(format);
    context.comment_definitions = comment_definitions;
    let source = content;
    let content = root_blocks(children, &mut context);

    // Decode frontmatter (which may have a `type`, but defaults to `Article`)
    let mut node = if let Some(yaml) = context.yaml.take() {
        match decode_frontmatter(&yaml, node_type).0 {
            Node::Article(rest) => Node::Article(Article {
                content,
                frontmatter: Some(yaml),
                ..rest
            }),
            _ => Node::Article(Article {
                frontmatter: Some(yaml),
                content,
                ..Default::default()
            }),
        }
    } else {
        Node::Article(Article::new(content))
    };

    // Link footnotes to the `Note` inlines in the content
    if !context.footnotes.is_empty() {
        context.walk(&mut node);
    }

    // Build Comment nodes from extracted definitions and assign to article
    if !context.comment_definitions.is_empty()
        && let Node::Article(ref mut article) = node
    {
        let mut top_level: Vec<Comment> = Vec::new();
        let mut replies: HashMap<String, Vec<Comment>> = HashMap::new();

        for (
            id,
            CommentDefinition {
                by,
                at,
                parent,
                content,
            },
        ) in mem::take(&mut context.comment_definitions)
        {
            let content = decode_blocks(&content, &mut Context::new(context.format.clone()));
            let parent_id = parent;
            let is_reply = parent_id.is_some();

            let comment = Comment {
                id: Some(id.clone()),
                authors: by.map(|by| {
                    by.split(';')
                        .map(str::trim)
                        .filter(|name| !name.is_empty())
                        .map(|name| {
                            Author::from_str(name).unwrap_or_else(|_| Author::Person(name.into()))
                        })
                        .collect()
                }),
                date_published: at.map(DateTime::new),
                content,
                options: Box::new(CommentOptions {
                    parent_item: parent_id.clone(),
                    start_location: if !is_reply {
                        Some(format!("#comment-{id}-start"))
                    } else {
                        None
                    },
                    end_location: if !is_reply {
                        Some(format!("#comment-{id}-end"))
                    } else {
                        None
                    },
                    ..Default::default()
                }),
                ..Default::default()
            };

            if let Some(parent_id) = parent_id {
                replies.entry(parent_id).or_default().push(comment);
            } else {
                top_level.push(comment);
            }
        }

        // Group by parent first so a child can precede its parent in the source.
        let mut pending: Vec<_> = top_level.iter_mut().collect();
        while let Some(comment) = pending.pop() {
            if let Some(id) = &comment.id
                && let Some(children) = replies.remove(id)
            {
                pending.extend(comment.options.comments.insert(children));
            }
        }
        for _ in replies.values().flatten() {
            context.lost("Comment.parentItem");
        }

        if !top_level.is_empty() {
            article.options.comments = Some(top_level);
        }
    }

    // Map the position of the root node
    context.map_position(&position, node.node_type(), node.node_id());

    let info = DecodeInfo {
        messages,
        losses: context.losses,
        mapping: source_mapping(source, &offsets, &comments, context.mapping),
        ..Default::default()
    };

    Ok((node, info))
}

/// Byte offsets at points where a preprocessing pass changes the distance
/// between the source and the output. Unchanged regions need no storage.
#[derive(Default)]
struct Offsets(Vec<(usize, usize)>);

impl Offsets {
    fn mark(&mut self, output: usize, source: usize) {
        let (last_out, last_src) = self.0.last().copied().unwrap_or_default();
        if output - last_out != source - last_src {
            self.0.push((output, source));
        }
    }

    fn original(&self, byte: usize) -> usize {
        let i = self.0.partition_point(|&(out, _)| out <= byte);
        let (out, src) = self.0[..i].last().copied().unwrap_or_default();
        let original = src + (byte - out);
        self.0
            .get(i)
            .map_or(original, |&(_, next)| original.min(next))
    }
}

/// Account for both CRLF and the missing final newline when tracking lines.
fn lines(input: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut offset = 0;
    input.split_inclusive('\n').map(move |line| {
        let start = offset;
        offset += line.len();
        (
            start,
            line.strip_suffix("\r\n")
                .or_else(|| line.strip_suffix('\n'))
                .unwrap_or(line),
        )
    })
}

/// Translate parser byte offsets back through comment removal and preprocessing,
/// then convert to the original document's character indices.
fn source_mapping(
    source: &str,
    offsets: &Offsets,
    comments: &Offsets,
    mapping: Mapping,
) -> Mapping {
    // A multibyte character occupies one character position. Only store the
    // cumulative excess bytes where the byte-to-character offset changes.
    let mut unicode = Offsets::default();
    for (index, (byte, ch)) in source.char_indices().enumerate() {
        if ch.len_utf8() > 1 {
            unicode.mark(byte + ch.len_utf8(), index + 1);
        }
    }
    let to_char = |byte| {
        let byte = offsets.original(comments.original(byte)).min(source.len());
        unicode.original(byte)
    };
    let mut result = Mapping::default();
    for entry in mapping.entries() {
        let range = if entry.node_type == NodeType::Article {
            0..unicode.original(source.len())
        } else {
            to_char(entry.range.start)..to_char(entry.range.end)
        };
        result.add(
            range.start,
            range.end,
            entry.node_type,
            entry.node_id.clone(),
            entry.property,
            entry.authorship,
        );
    }
    result
}

/// Resolve forward references across the whole document, including nested blocks.
fn root_blocks(mut children: Vec<mdast::Node>, context: &mut Context) -> Vec<Block> {
    type Definitions = HashMap<String, mdast::Definition>;

    fn collect(nodes: &[mdast::Node], defs: &mut Definitions) {
        for node in nodes {
            if let mdast::Node::Definition(def) = node {
                defs.entry(def.identifier.clone())
                    .or_insert_with(|| def.clone());
            } else if let Some(children) = node.children() {
                collect(children, defs);
            }
        }
    }

    fn resolve(nodes: &mut Vec<mdast::Node>, defs: &Definitions) {
        nodes.retain(|node| !matches!(node, mdast::Node::Definition(_)));
        for node in nodes {
            if let Some(children) = node.children_mut() {
                resolve(children, defs);
            }
            match node {
                mdast::Node::LinkReference(link) => {
                    if let Some(def) = defs.get(&link.identifier) {
                        *node = mdast::Node::Link(mdast::Link {
                            children: mem::take(&mut link.children),
                            position: link.position.take(),
                            url: def.url.clone(),
                            title: def.title.clone(),
                        });
                    }
                }
                mdast::Node::ImageReference(image) => {
                    if let Some(def) = defs.get(&image.identifier) {
                        *node = mdast::Node::Image(mdast::Image {
                            alt: mem::take(&mut image.alt),
                            position: image.position.take(),
                            url: def.url.clone(),
                            title: def.title.clone(),
                        });
                    }
                }
                _ => {}
            }
        }
    }

    let mut defs = Definitions::new();
    collect(&children, &mut defs);
    if !defs.is_empty() {
        resolve(&mut children, &defs);
    }
    mds_to_blocks(children, context)
}

/// Decode a Markdown string to blocks
///
/// Because this is parsing a standalone fragment of Markdown, and the `to_mdast` function,
/// will ignore any footnote references that do not have a corresponding footnote content,
/// it is necessary to add fake footnote content to the Markdown before parsing.
fn decode_blocks(md: &str, context: &mut Context) -> Vec<Block> {
    static FOOTNOTE_REGEX: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\[\^\w+\]").expect("invalid regex"));

    let captures = FOOTNOTE_REGEX.captures_iter(md);

    let mut md = if matches!(context.format, Format::Myst) {
        preprocess_myst(md, &mut Offsets::default())
    } else {
        md.to_string()
    };
    for capture in captures {
        md.push_str("\n\n");
        md.push_str(&capture[0]);
        md.push_str(":\n\n");
    }

    match to_mdast(&md, &parse_options(&context.format)) {
        Ok(mdast::Node::Root(Root { children, .. })) => root_blocks(children, context),
        _ => vec![],
    }
}

/// Decode a string to inlines
fn decode_inlines(md: &str, context: &mut Context) -> Vec<Inline> {
    match to_mdast(md, &parse_options(&context.format)) {
        Ok(mdast::Node::Root(Root { children, .. })) => {
            if let Some(mdast::Node::Paragraph(mdast::Paragraph { children, .. })) =
                children.first()
            {
                mds_to_inlines(children.clone(), context)
            } else {
                vec![]
            }
        }
        _ => vec![],
    }
}

/// Parse the marker at the start of a Markdown fenced code line.
fn markdown_fence_marker(line: &str) -> Option<(char, usize, &str)> {
    let trimmed = line.trim_start_matches(' ');
    if line.len() - trimmed.len() > 3 {
        return None;
    }

    let marker = trimmed.chars().next()?;
    if !matches!(marker, '`' | '~') {
        return None;
    }

    let marker_len = trimmed.chars().take_while(|char| *char == marker).count();
    (marker_len >= 3).then(|| (marker, marker_len, &trimmed[marker_len..]))
}

#[derive(Default)]
struct CodeFence(Option<(char, usize)>);

impl CodeFence {
    /// Includes both delimiters. Shorter fences and other markers are literal.
    fn consume(&mut self, line: &str) -> bool {
        let Some((marker, len, rest)) = markdown_fence_marker(line) else {
            return self.0.is_some();
        };
        if let Some((open, width)) = self.0 {
            if marker == open && len >= width && rest.trim().is_empty() {
                self.0 = None;
            }
        } else if marker == '`' && rest.contains('`') {
            return false;
        } else {
            self.0 = Some((marker, len));
        }
        true
    }
}

/// Preprocess Markdown
pub fn preprocess(input: &str) -> String {
    preprocess_with_offsets(input, &mut Offsets::default())
}

fn preprocess_with_offsets(input: &str, offsets: &mut Offsets) -> String {
    let mut output = String::new();

    let mut empty_line_needed = false;
    static TAG: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"<(/?)(div|table|details)(?:\s[^>]*)?>").expect("valid HTML tag regex")
    });
    let mut html_tag = None;
    let mut depth = 0usize;
    let mut fence = CodeFence::default();
    let mut in_math_block = false;
    for (start, line) in lines(input) {
        if empty_line_needed && !line.is_empty() {
            output.push('\n');
        }
        offsets.mark(output.len(), start);
        empty_line_needed = false;
        if html_tag.is_none() && !in_math_block {
            if fence.consume(line) {
                output.push_str(line);
                output.push('\n');
                continue;
            }
            if line == "<hr>" {
                output.push_str("***");
                offsets.mark(output.len(), start + line.len());
                output.push_str("\n\n");
                continue;
            }
        }

        // Include matching tags on the opening line and nested elements.
        if html_tag.is_some() || (!in_math_block && line.starts_with('<') && line.ends_with('>')) {
            for caps in TAG.captures_iter(line) {
                let Some(name) = caps.get(2) else { continue };
                if html_tag.is_none() && name.start() == 1 {
                    html_tag = Some(name.as_str());
                    output.push_str("``````````html raw\n");
                    offsets.mark(output.len(), start);
                }
                if html_tag == Some(name.as_str()) {
                    if caps[1].is_empty() {
                        depth += 1;
                    } else {
                        depth = depth.saturating_sub(1);
                    }
                }
            }
            if html_tag.is_some() {
                output.push_str(line);
                output.push('\n');
                if depth == 0 {
                    output.push_str("``````````");
                    offsets.mark(output.len(), start + line.len());
                    output.push_str("\n\n");
                    html_tag = None;
                }
                continue;
            }
        }

        if !in_math_block && line.starts_with(":::") {
            if !output.is_empty() && !output.ends_with("\n\n") {
                output.push('\n');
                offsets.mark(output.len(), start);
            }
            empty_line_needed = true;
        }

        // Convert LaTeX delimiters and record the boundaries of each replacement.
        let trimmed = line.trim();
        if (!in_math_block && trimmed == r"\[") || (in_math_block && trimmed == r"\]") {
            in_math_block = !in_math_block;
            output.push_str("$$");
            offsets.mark(output.len(), start + line.len());
        } else if !in_math_block && line.contains('\\') {
            let mut from = 0;
            for (i, _) in line.match_indices('\\') {
                if matches!(line.as_bytes().get(i + 1), Some(b'(' | b')')) {
                    output.push_str(&line[from..i]);
                    output.push('$');
                    from = i + 2;
                    offsets.mark(output.len(), start + from);
                }
            }
            output.push_str(&line[from..]);
        } else {
            output.push_str(line);
        }
        output.push('\n');
    }
    output
}

/// Convert only the outermost MyST directives. Nested directives are handled
/// when their parent's body is parsed, regardless of their relative fence widths.
fn preprocess_myst(myst: &str, offsets: &mut Offsets) -> String {
    // Literal backtick fences in the body must never close the synthetic fence.
    let width = myst
        .lines()
        .filter_map(markdown_fence_marker)
        .filter_map(|(marker, len, _)| (marker == '`').then_some(len))
        .max()
        .unwrap_or(2)
        + 1;
    let backticks = "`".repeat(width);
    let mut md = String::with_capacity(myst.len());
    let mut depth = 0;
    let mut fence = CodeFence::default();
    for (start, line) in lines(myst) {
        offsets.mark(md.len(), start);
        let mut convert = false;
        let rest = line.trim_start_matches(':');
        if !fence.consume(line) && line.starts_with(":::") {
            if rest.trim().is_empty() && depth > 0 {
                depth -= 1;
                convert = depth == 0;
            } else if let Some((name, _)) = rest.strip_prefix('{').and_then(|s| s.split_once('}'))
                && !matches!(name, "elif" | "else")
                && (depth > 0 || !matches!(name, "if" | "for"))
            {
                // At top level control flow is handled by the block parser.
                convert = depth == 0;
                depth += 1;
            }
        }
        if convert {
            md.push_str(&backticks);
            md.push_str(rest);
        } else {
            md.push_str(line);
        }
        offsets.mark(md.len(), start + line.len());
        md.push('\n');
    }
    md
}

/// Markdown parsing options
fn parse_options(format: &Format) -> ParseOptions {
    // Use GitHub Flavoured Markdown with the following differences
    let mut options = ParseOptions::gfm();

    // Enable frontmatter
    options.constructs.frontmatter = true;

    // Enable inline and block math
    options.constructs.math_text = true;
    options.constructs.math_flow = true;

    // Enable inline code so that backtick code spans take precedence
    // over dollar-sign math (e.g. `$code$` should be code, not math).
    // Custom handling of code attributes (e.g. `code`{python}), MyST roles,
    // and QMD code expressions is done in post-processing in `mds_to_inlines`.
    options.constructs.code_text = true;

    // Do not enable indented code blocks for Stencila Markdown to avoid
    // conflict with indentation within fenced divs
    options.constructs.code_indented = !matches!(format, Format::Smd);

    // Do not parse GFM single strikethrough since we use that for subscripts
    options.constructs.gfm_strikethrough = false;

    // Do not parse GFM autolinks because this interferes with our parsing
    // of <a> and <img> HTML tags. Instead we implement that separately.
    options.constructs.gfm_autolink_literal = false;

    // Do not handle embedded HTML, instead parse manually
    options.constructs.html_text = false;
    options.constructs.html_flow = false;

    options
}

#[derive(Default)]
struct Context {
    /// The format being decoded
    format: Format,

    /// YAML frontmatter
    yaml: Option<String>,

    /// Footnote content
    footnotes: HashMap<String, Vec<Block>>,

    /// Resolved definitions for subsequent references, with nested notes filled in.
    resolved_notes: HashMap<String, Vec<Block>>,

    /// Comment definitions extracted during preprocessing
    comment_definitions: IndexMap<String, CommentDefinition>,

    /// Losses during decoding
    losses: Losses,

    /// Position-to-node mapping
    mapping: Mapping,

    /// Start positions of nodes
    map_stack: Vec<(usize, NodeType, NodeId)>,

    /// Preserve newlines in paragraphs
    ///
    /// By default newlines in paragraphs are converted to a single space.
    /// But in admonitions, for correct parsing, they need to be retained.
    preserve_newlines: bool,
}

impl Context {
    fn new(format: Format) -> Self {
        Self {
            format,
            ..Default::default()
        }
    }

    /// Store footnote content so that it can be assigned to the footnote itself later
    fn footnote(&mut self, id: String, blocks: Vec<Block>) {
        self.footnotes.insert(id, blocks);
    }

    /// Record the loss of a MDAST type
    fn lost(&mut self, label: &str) {
        self.losses.add(label)
    }

    /// Map the position of a node in the source using an optional (but normally present) `mdast::Position`
    fn map_position(
        &mut self,
        position: &Option<Position>,
        node_type: NodeType,
        node_id: Option<NodeId>,
    ) {
        if let (Some(position), Some(node_id)) = (position, node_id) {
            self.mapping.add(
                position.start.offset,
                position.end.offset,
                node_type,
                node_id,
                None,
                None,
            );
        }
    }

    /// Map the position of a node in the source using a `Range<usize>` span
    fn map_span(&mut self, span: Range<usize>, node_type: NodeType, node_id: Option<NodeId>) {
        if let Some(node_id) = node_id {
            self.mapping
                .add(span.start, span.end, node_type, node_id, None, None);
        }
    }

    /// Record the start position of a node in the source
    fn map_start(&mut self, offset: usize, node_type: NodeType, node_id: NodeId) {
        self.map_stack.push((offset, node_type, node_id));
    }

    /// Map the position of a node in the source using the previously stored start
    fn map_end(&mut self, end: usize) {
        if let Some((start, node_type, node_id)) = self.map_stack.pop() {
            self.mapping.add(start, end, node_type, node_id, None, None);
        }
    }

    /// Replace an entry in the mapping
    fn map_replace(&mut self, node_id: NodeId, new_node_type: NodeType, new_node_id: NodeId) {
        self.mapping.replace(node_id, new_node_type, new_node_id);
    }

    /// Extend an entry in the mapping to the end range of another
    fn map_extend(&mut self, first_node_id: NodeId, second_node_id: NodeId) {
        self.mapping.extend(first_node_id, second_node_id);
    }

    /// Remove an entry for a node id from the mapping
    fn map_remove(&mut self, node_id: NodeId) {
        self.mapping.remove(node_id);
    }
}

impl VisitorMut for Context {
    /// Apply footnote content to inline notes
    fn visit_inline(&mut self, inline: &mut Inline) -> WalkControl {
        if let Inline::Note(note) = inline
            && let Some(id) = note.id.take()
        {
            if let Some(mut content) = self.footnotes.remove(&id) {
                // Remove before descending so recursive references terminate.
                self.walk(&mut content);
                self.resolved_notes.insert(id, content.clone());
                note.content = content;
            } else if let Some(content) = self.resolved_notes.get(&id) {
                // Repeated notes need distinct node IDs.
                note.content = stencila_codec::stencila_schema::replicate(content)
                    .unwrap_or_else(|_| content.clone());
            }
            return WalkControl::Break;
        }

        WalkControl::Continue
    }
}

/// Extract comment definitions from markdown text
///
/// Finds `[>>id]: content` blocks (similar to footnote definitions) and
/// removes them from the markdown, returning the cleaned text and a map
/// of comment id to raw markdown content.
#[derive(Default)]
struct CommentDefinition {
    by: Option<String>,
    at: Option<String>,
    parent: Option<String>,
    content: String,
}

fn extract_comment_definitions(
    input: &str,
    offsets: &mut Offsets,
) -> (String, IndexMap<String, CommentDefinition>) {
    static COMMENT_DEF_REGEX: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^\[>>([a-zA-Z0-9._-]+)\](\{[^}]*\})?:\s*(.*)$").expect("invalid regex")
    });

    let mut cleaned = String::new();
    let mut defs = IndexMap::new();
    let mut current_id: Option<String> = None;
    let mut current_def = CommentDefinition::default();
    let mut fence = CodeFence::default();

    for (start, line) in lines(input) {
        if !fence.consume(line) {
            if let Some(caps) = COMMENT_DEF_REGEX.captures(line) {
                // Flush previous definition
                if let Some(id) = current_id.take() {
                    current_def.content = current_def.content.trim().to_string();
                    defs.insert(id, current_def);
                    current_def = CommentDefinition::default();
                }
                current_id = Some(caps[1].to_string());

                if let Some(attrs_str) = caps.get(2).map(|mat| mat.as_str())
                    && let Ok(options) = attrs.parse(Located::new(attrs_str))
                {
                    for (name, value) in options {
                        match (name, value) {
                            ("by", Some(Node::String(by))) => current_def.by = Some(by),
                            ("at", Some(node)) => {
                                current_def.at = node_to_option_datetime(node).map(|dt| dt.value)
                            }
                            ("parent", Some(Node::String(parent))) => {
                                current_def.parent = Some(parent)
                            }
                            _ => {}
                        }
                    }
                }

                let first_line = &caps[3];
                if !first_line.is_empty() {
                    current_def.content.push_str(first_line);
                    current_def.content.push('\n');
                }
                continue;
            }

            if current_id.is_some() {
                if let Some(line) = line.strip_prefix("    ") {
                    // Continuation line (4-space indent)
                    current_def.content.push_str(line);
                    current_def.content.push('\n');
                    continue;
                } else if line.trim().is_empty() {
                    // Blank line within definition (paragraph separator)
                    current_def.content.push('\n');
                    continue;
                } else {
                    // Non-continuation line: flush the definition
                    if let Some(id) = current_id.take() {
                        current_def.content = current_def.content.trim().to_string();
                        defs.insert(id, current_def);
                        current_def = CommentDefinition::default();
                    }
                }
            }
        }

        offsets.mark(cleaned.len(), start);
        cleaned.push_str(line);
        cleaned.push('\n');
    }

    // Flush final definition
    if let Some(id) = current_id {
        current_def.content = current_def.content.trim().to_string();
        defs.insert(id, current_def);
    }

    (cleaned, defs)
}
