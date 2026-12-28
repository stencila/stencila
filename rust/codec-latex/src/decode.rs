use itertools::Itertools;

use stencila_codec::{
    DecodeInfo, DecodeOptions,
    eyre::Result,
    stencila_format::Format,
    stencila_schema::{
        AppendixBreak, Article, Author, Bibliography, Block, Citation, CitationGroup, CitationMode,
        CitationOptions, CodeChunk, CodeExpression, CompilationMessage, DateTime, ForBlock,
        Heading, IfBlock, IfBlockClause, IncludeBlock, Inline, InlinesBlock, Island, LabelType,
        Link, MathBlock, MessageLevel, Node, Paragraph, Primitive, RawBlock, Section, SectionType,
        VisitorMut,
        shortcuts::{em, stg, t},
    },
};
use stencila_codec_pandoc::{pandoc_from_format, root_from_pandoc};

use crate::scan::{Item, Scanner, items};

/// Decode LaTeX
pub(super) async fn decode(
    latex: &str,
    options: Option<DecodeOptions>,
) -> Result<(Node, DecodeInfo)> {
    let wrapped;
    let latex = if let Some(opts) = &options
        && !opts.island_wrap.is_empty()
    {
        wrapped = wrap_island_envs(latex, &opts.island_wrap);
        &wrapped
    } else {
        latex
    };
    // Default to coarse decoding to avoid loss of LaTeX not recognized by Pandoc
    let (mut node, info) = if options
        .as_ref()
        .and_then(|opts| opts.coarse)
        .unwrap_or(true)
    {
        coarse(latex, options)
    } else {
        fine(latex, options).await
    }?;
    if let Node::Article(article) = &mut node {
        apply_bibliography(latex, article);
    }
    Ok((node, info))
}

/// The scanner excludes literal examples and comments, including in the preamble.
fn arguments<'a>(source: &'a str, names: &'a [&str]) -> impl Iterator<Item = &'a str> {
    let mut scanner = Scanner::new(source);
    std::iter::from_fn(move || {
        while let Some((_, name)) = scanner.next() {
            if name == "begin" {
                if let Some(env) = scanner.arg() {
                    if env == "chunk" {
                        scanner.body(env)?;
                    } else if names.contains(&env) {
                        return scanner.body(env);
                    }
                }
            } else if names.contains(&name) {
                if name == "addbibresource" {
                    scanner.option();
                }
                if let Some(value) = scanner.arg() {
                    return Some(value);
                }
            }
        }
        None
    })
}

/// Convert simple markup to structured inlines. Leave unfamiliar commands
/// in the original raw block to avoid escaping them as ordinary text.
fn heading_inlines(source: &str) -> Option<Vec<Inline>> {
    let mut scan = Scanner::new(source);
    let mut inlines = Vec::new();
    let mut cursor = 0;
    while let Some((start, name)) = scan.next() {
        if start > cursor {
            inlines.push(t(&source[cursor..start]));
        }
        inlines.push(match name {
            "emph" => em(heading_inlines(scan.arg()?)?),
            "textbf" => stg(heading_inlines(scan.arg()?)?),
            "&" | "%" | "#" | "_" | "{" | "}" | "$" => t(name),
            _ => return None,
        });
        cursor = scan.pos;
    }
    if cursor < source.len() {
        inlines.push(t(&source[cursor..]));
    }
    Some(inlines)
}

/// Extract bibliography source from LaTeX
///
/// Returns the bibliography source path and any compilation messages
fn extract_bibliography(latex: &str) -> (Option<Bibliography>, Vec<CompilationMessage>) {
    let mut messages = Vec::new();
    let matches: Vec<_> = arguments(latex, &["bibliography", "addbibresource"])
        .flat_map(|sources| sources.split(','))
        .map(str::trim)
        .filter(|source| !source.is_empty())
        .collect();

    if matches.is_empty() {
        return (None, messages);
    }

    // Warn if multiple bibliography sources found
    if matches.len() > 1 {
        messages.push(CompilationMessage::new(
            MessageLevel::Warning,
            format!(
                "Multiple bibliography sources found ({}), using first",
                matches.len()
            ),
        ));
    }

    // Get the first match
    let source = matches[0].to_string();

    // Ensure .bib extension
    let source = if source.ends_with(".bib") {
        source
    } else {
        format!("{}.bib", source)
    };

    (
        Some(Bibliography {
            source,
            ..Default::default()
        }),
        messages,
    )
}

fn extract_title(latex: &str) -> Option<Vec<Inline>> {
    let title = arguments(latex, &["title"]).next()?.trim();
    Some(heading_inlines(title).unwrap_or_else(|| vec![t(title)]))
}

fn extract_authors(latex: &str) -> Option<Vec<Author>> {
    let authors = arguments(latex, &["author"])
        .flat_map(|value| {
            let mut scan = Scanner::new(value);
            let mut text = String::new();
            let mut cursor = 0;
            while let Some((start, command)) = scan.next() {
                if matches!(command, "thanks" | "footnote" | "textsuperscript")
                    && scan.arg().is_some()
                {
                    text.push_str(&value[cursor..start]);
                    cursor = scan.pos;
                }
            }
            text.push_str(&value[cursor..]);
            text.split(r"\and")
                .flat_map(|s| s.split(r"\\"))
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .filter_map(|s| s.parse().ok())
                .collect::<Vec<Author>>()
        })
        .collect::<Vec<_>>();
    (!authors.is_empty()).then_some(authors)
}

fn extract_date(latex: &str) -> Option<DateTime> {
    let date = arguments(latex, &["date"]).next()?.trim();
    (!date.is_empty() && date != r"\today").then(|| DateTime::new(date.into()))
}

fn extract_keywords(latex: &str) -> Option<Vec<String>> {
    let keywords = arguments(latex, &["keywords"]).next()?;
    Some(
        keywords
            .split([',', ';'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect(),
    )
}

fn extract_abstract(latex: &str) -> Option<Vec<Block>> {
    let body = arguments(latex, &["abstract"]).next()?.trim();
    (!body.is_empty()).then(|| vec![Block::Paragraph(Paragraph::new(vec![t(body)]))])
}

/// Decode LaTeX with the `--fine` option
///
/// Transforms custom LaTeX commands and environments into those recognized by
/// Pandoc. See the `pandoc-codec/src/blocks.rs` for why we encode things as we do below.
pub(super) async fn fine(
    latex: &str,
    options: Option<DecodeOptions>,
) -> Result<(Node, DecodeInfo)> {
    // Extract metadata from the original LaTeX before transformation
    let authors = extract_authors(latex);
    let keywords = extract_keywords(latex);
    let r#abstract = extract_abstract(latex);

    let mut extensions = crate::fine::Extensions::new(latex);
    let style = options.as_ref().and_then(|opts| opts.island_style.clone());
    let latex = extensions.transform(latex, &style);
    // Request only authored identifiers. Otherwise Pandoc synthesizes a
    // label from the text of every heading.
    let pandoc = pandoc_from_format(&latex, None, "latex-auto_identifiers", &options).await?;
    let (mut node, info) = root_from_pandoc(pandoc, Format::Latex, &options)?;
    extensions.walk(&mut node);

    // Apply extracted metadata to the article if not already set by Pandoc
    let node = if let Node::Article(mut article) = node {
        // Only set authors if not already set by Pandoc
        if article.authors.is_none()
            && let Some(authors) = authors
            && !authors.is_empty()
        {
            article.authors = Some(authors);
        }

        // Only set keywords if not already set
        if article.options.keywords.is_none()
            && let Some(keywords) = keywords
            && !keywords.is_empty()
        {
            article.options.keywords = Some(keywords);
        }

        // Only set abstract if not already set or empty
        // Pandoc may create an abstract with empty paragraphs, so check for that
        if (article.r#abstract.is_none()
            || article.r#abstract.as_ref().is_some_and(|a| {
                a.is_empty()
                    || a.iter()
                        .all(|b| matches!(b, Block::Paragraph(p) if p.content.is_empty()))
            }))
            && let Some(r#abstract) = r#abstract
            && !r#abstract.is_empty()
        {
            article.r#abstract = Some(r#abstract);
        }

        Node::Article(article)
    } else {
        node
    };

    Ok((node, info))
}

/// Decode LaTeX with the `--coarse` option
///
/// Decodes into an [`Article`] with only [`RawBlock`]s and executable block types
pub(super) fn coarse(latex: &str, options: Option<DecodeOptions>) -> Result<(Node, DecodeInfo)> {
    let options = options.unwrap_or_default();

    let mut article = Article::new(latex_to_blocks(latex, &options.island_style));
    article.title = extract_title(latex).filter(|title| !title.is_empty());
    article.authors = extract_authors(latex);
    article.date_published = extract_date(latex);
    article.options.keywords = extract_keywords(latex).filter(|keywords| !keywords.is_empty());
    article.r#abstract = extract_abstract(latex);
    Ok((Node::Article(article), DecodeInfo::none()))
}

fn apply_bibliography(latex: &str, article: &mut Article) {
    let (bibliography, messages) = extract_bibliography(latex);
    article.options.bibliography = bibliography;
    // The schema records citation mode but not whether the document uses
    // biblatex or natbib. Retain the package for fragments without a preamble.
    let mut scanner = Scanner::new(latex);
    let mut biblatex = false;
    while let Some((_, name)) = scanner.next() {
        match name {
            "begin" if scanner.arg() == Some("chunk") => {
                scanner.body("chunk");
            }
            "usepackage" | "RequirePackage" => {
                scanner.option();
                if let Some(packages) = scanner.arg()
                    && let Some(package) = packages
                        .split(',')
                        .map(str::trim)
                        .find(|p| matches!(*p, "natbib" | "biblatex"))
                {
                    biblatex = package == "biblatex";
                    break;
                }
            }
            "parencite" | "textcite" | "addbibresource" => biblatex = true,
            _ => {}
        }
    }
    if biblatex {
        article.options.extra.get_or_insert_default().insert(
            "latexCitationPackage".into(),
            Primitive::String("biblatex".into()),
        );
    }
    if !messages.is_empty() {
        article
            .options
            .compilation_messages
            .get_or_insert_default()
            .extend(messages);
    }
}

/// Only wrap outermost matching environments. Skip manual islands and code.
fn wrap_island_envs(input: &str, names: &[String]) -> String {
    let mut scan = Scanner::new(input);
    let mut output = String::new();
    let mut cursor = 0;
    while let Some((start, command)) = scan.next() {
        if command != "begin" {
            continue;
        }
        let Some(env) = scan.arg() else { continue };
        if matches!(env, "island" | "chunk") {
            scan.body(env);
        } else if names.iter().any(|name| name == env) && scan.body(env).is_some() {
            output.push_str(&input[cursor..start]);
            output.push_str(r"\begin{island}[auto]");
            output.push_str(&input[start..scan.pos]);
            output.push_str(r"\end{island}");
            cursor = scan.pos;
        }
    }
    output.push_str(&input[cursor..]);
    output
}

pub(super) fn include_path(source: &str) -> String {
    if std::path::Path::new(source).extension().is_none() {
        format!("{source}.tex")
    } else {
        source.to_string()
    }
}

pub(super) fn raw(source: &str) -> Block {
    Block::RawBlock(RawBlock::new(Format::Latex.to_string(), source.into()))
}

fn inline(content: Inline) -> Block {
    Block::InlinesBlock(InlinesBlock::new(vec![content]))
}

pub(super) fn citation(
    name: &str,
    first: Option<&str>,
    second: Option<&str>,
    keys: &str,
) -> Option<Inline> {
    let citation_mode = match name {
        "cite" => None,
        "citet" | "textcite" => Some(CitationMode::Narrative),
        "citeauthor" => Some(CitationMode::NarrativeAuthor),
        "citeyear" => Some(CitationMode::NarrativeYear),
        _ => Some(CitationMode::Parenthetical),
    };
    let (prefix, suffix) = if second.is_some() {
        (first, second)
    } else {
        (None, first)
    };
    let mut citations: Vec<Citation> = keys
        .split(',')
        .map(str::trim)
        .filter(|key| !key.is_empty())
        .map(|key| Citation {
            target: key.to_string(),
            citation_mode,
            options: Box::new(CitationOptions {
                citation_prefix: prefix.filter(|s| !s.is_empty()).map(String::from),
                citation_suffix: suffix.filter(|s| !s.is_empty()).map(String::from),
                ..Default::default()
            }),
            ..Default::default()
        })
        .collect();
    match citations.len() {
        0 => None,
        1 => Some(Inline::Citation(citations.remove(0))),
        _ => Some(Inline::CitationGroup(CitationGroup::new(citations))),
    }
}

pub(super) fn print_bibliography(source: &str) -> Block {
    // Other formats can populate the section. LaTeX needs the original
    // directive, including any filters and custom title.
    Block::Section(Section {
        content: vec![raw(source)],
        section_type: Some(SectionType::References),
        ..Default::default()
    })
}

fn latex_to_blocks(latex: &str, island_style: &Option<String>) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut cursor = 0;
    for (start, end, item) in items(latex) {
        let source = &latex[start..end];
        let block = match item {
            Item::Expr(code) => inline(Inline::CodeExpression(CodeExpression {
                code: code.into(),
                ..Default::default()
            })),
            Item::Ref(name, target) => inline(Inline::Link(Link {
                target: format!("#{target}"),
                label_only: (name == "ref").then_some(true),
                ..Default::default()
            })),
            Item::Cite(name, first, second, keys) => {
                let Some(cite) = citation(name, first, second, keys) else {
                    continue;
                };
                inline(cite)
            }
            Item::Input(path) => Block::IncludeBlock(IncludeBlock::new(include_path(path))),
            Item::Appendix => Block::AppendixBreak(AppendixBreak::new()),
            Item::Heading(level, title, id) => {
                let Some(content) = heading_inlines(title) else {
                    continue;
                };
                Block::Heading(Heading {
                    id: id.map(String::from),
                    level,
                    content,
                    ..Default::default()
                })
            }
            Item::Math(env, body) => {
                // Keep the outer environment (including the star) and row labels.
                // Only a single trailing label can safely move to MathBlock.id.
                let labels: Vec<_> = arguments(body, &["label"]).collect();
                let id = labels.last().map(|id| id.to_string());
                let code = if let [label] = labels.as_slice()
                    && let Some(before) =
                        body.trim_end().strip_suffix(&format!(r"\label{{{label}}}"))
                {
                    format!(r"\begin{{{env}}}{before}\end{{{env}}}")
                } else {
                    source.trim_end().to_string()
                };
                Block::MathBlock(MathBlock {
                    id,
                    code: code.into(),
                    math_language: Some("tex".into()),
                    ..Default::default()
                })
            }
            Item::Chunk(options, code) => Block::CodeChunk(chunk(options, code)),
            Item::For(variable, code, body) => Block::ForBlock(ForBlock {
                variable: variable.into(),
                code: code.into(),
                content: latex_to_blocks(body, island_style),
                ..Default::default()
            }),
            Item::If(code, body) => Block::IfBlock(IfBlock::new(vec![IfBlockClause {
                code: code.into(),
                content: latex_to_blocks(body, island_style),
                ..Default::default()
            }])),
            Item::Island(options, body) => {
                let mut island = island(options, body, island_style);
                island.content = latex_to_blocks(body, island_style);
                Block::Island(island)
            }
            Item::PrintBibliography => print_bibliography(source),
            // Keep BibTeX commands with the surrounding raw LaTeX.
            Item::Bibtex => continue,
        };
        if start > cursor {
            blocks.push(raw(&latex[cursor..start]));
        }
        blocks.push(block);
        cursor = end;
    }
    if cursor < latex.len() {
        blocks.push(raw(&latex[cursor..]));
    }
    blocks
}

pub(super) fn chunk(options: Option<&str>, code: &str) -> CodeChunk {
    let mut id = None;
    let mut programming_language = None;
    let mut is_echoed = None;
    let mut execution_mode = None;
    let mut execution_bounds = None;
    let mut is_hidden = None;
    let mut code_options = Vec::new();
    if let Some(options) = options {
        for option in options
            .split(',')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
        {
            if option == "hide" {
                is_hidden = Some(true);
            } else if option == "echo" {
                is_echoed = Some(true);
            } else if let Ok(mode) = option.parse() {
                execution_mode = Some(mode);
            } else if let Ok(bounds) = option.parse() {
                execution_bounds = Some(bounds);
            } else if !option.contains("=") && programming_language.is_none() {
                programming_language = Some(option.to_string());
            } else if let Some((name, value)) = option.split("=").map(|s| s.trim()).collect_tuple()
            {
                if name == "id" {
                    id = Some(value.to_string())
                } else if name == "hide" {
                    is_hidden = Some(value.to_lowercase() == "true")
                } else if name == "echo" {
                    is_echoed = Some(value.to_lowercase() == "true")
                } else if name == "results" {
                    // Handle knitr results option: results=hide, results='hide', results="hide"
                    let value = value.trim_matches(|c| c == '\'' || c == '"');
                    if value.eq_ignore_ascii_case("hide") || value.eq_ignore_ascii_case("false") {
                        is_hidden = Some(true);
                    }
                } else if name == "include" {
                    // Handle knitr include option: include=FALSE hides both code and output
                    if value.eq_ignore_ascii_case("false") {
                        is_echoed = Some(false);
                        is_hidden = Some(true);
                    }
                } else {
                    code_options.push((name, value))
                }
            }
        }
    }

    let code = if code_options.is_empty() {
        code.to_string()
    } else {
        let mut new_code = String::with_capacity(code.len() + code_options.len() * 20);
        for (name, value) in code_options {
            new_code.push_str(&match programming_language.as_deref() {
                Some("js" | "javascript") => ["// @", name, " ", value, "\n"].concat(),
                // Use Knitr style attribute comments: https://quarto.org/docs/reference/cells/cells-knitr.html
                _ => ["#| ", name, ": ", value, "\n"].concat(),
            });
        }
        new_code.push_str(code);
        new_code
    }
    .into();

    CodeChunk {
        id,
        programming_language,
        is_hidden,
        is_echoed,
        execution_mode,
        execution_bounds,
        code,
        ..Default::default()
    }
}

pub(super) fn island(
    options: Option<&str>,
    content: &str,
    island_style: &Option<String>,
) -> Island {
    let mut id = None;
    let mut is_automatic = None;
    let mut label_type = None;
    let mut label = None;
    let mut label_automatically = None;
    let mut style = island_style.clone();
    if let Some(options) = options {
        for option in options
            .split(',')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
        {
            if let Some((name, value)) = option.split("=").map(|s| s.trim()).collect_tuple() {
                if name == "label-type" {
                    label_type = match value.to_lowercase().as_str() {
                        "tab" | "table" => Some(LabelType::TableLabel),
                        "fig" | "figure" => Some(LabelType::FigureLabel),
                        _ => None,
                    }
                } else if name == "label" {
                    label = Some(value.to_string());
                    label_automatically = Some(false);
                } else if name == "style" {
                    style = Some(value.to_string())
                } else if name == "id" {
                    id = Some(value.to_string())
                }
            } else if option == "auto" {
                is_automatic = Some(true);
            } else if id.is_none() {
                id = Some(option.to_string())
            }
        }
    }

    // Extract all labels from the content (for subfigures/subtables)
    let mut other_ids = None;
    if id.is_none() {
        let labels: Vec<String> = arguments(content, &["label"]).map(String::from).collect();
        if !labels.is_empty() {
            // Use the last label as primary ID (main figure/table label is typically after caption)
            id = labels.last().cloned();
            // Store all labels for registration during compilation
            other_ids = Some(labels);
        }
    }

    if let (Some(id), None) = (&id, &label_type) {
        if id.starts_with("tab:") || id.starts_with("tbl-") {
            label_type = Some(LabelType::TableLabel);
        } else if id.starts_with("fig:") || id.starts_with("fig-") {
            label_type = Some(LabelType::FigureLabel);
        }
    }

    // Detect \ContinuedFloat in auto-wrapped islands, which indicates
    // this island continues the numbering of a previous island of the
    // same type. Only applies to auto-wrapped islands; manually authored
    // islands may contain \ContinuedFloat internally between multiple
    // figure environments and handle it within their own LaTeX.
    let is_continuation = if is_automatic == Some(true) && content.contains(r"\ContinuedFloat") {
        Some(true)
    } else {
        None
    };

    Island {
        id,
        is_automatic,
        is_continuation,
        label_type,
        label,
        label_automatically,
        other_ids,
        style,

        ..Default::default()
    }
}
