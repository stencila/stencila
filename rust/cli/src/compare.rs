//! The `compare` command
//!
//! A terminal-first adapter over the `stencila-node-compare` crate: it decodes two
//! local documents independently, compares them with neutral left/right roles, and
//! either prints a human-readable report, opens a side-by-side view of it in a
//! browser, or writes the `Comparison` artifact as JSON or YAML, optionally with
//! derived report metadata. Several outputs share one comparison.
//!
//! Only argument handling and input/output live here. Comparison itself comes from
//! `stencila-node-compare`, and the text and HTML renderings from
//! `stencila-node-compare-report`, so neither is duplicated for the terminal.

use std::{
    collections::BTreeMap,
    io::Write as _,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use clap::{Parser, ValueEnum};
use eyre::{Context, Result, bail};
use serde::Serialize;
use tempfile::TempPath;
use url::Url;

use stencila_cli_utils::{color_print::cstr, message};
use stencila_codecs::{DecodeOptions, EncodeOptions, LossesResponse, PageBox, PageMap};
use stencila_format::Format;
use stencila_node_compare::{
    CompareOptions, Comparison, DifferenceFilter, Normalization, Selector, Side,
    compare_with_options, node_paths,
};
use stencila_node_compare_report::{
    ReportMetadata, Snapshot, html_report_with_overlay, text_report,
};
use stencila_node_merge::{MergeOptions, MergeReport, merge_comparison_with_options};
use stencila_schema::Node;

/// Compare two documents
///
/// Compares the two documents semantically, rather than as text, and reports how
/// their nodes correspond and differ. Neither document is presumed correct: they are
/// simply the left and right snapshots that you selected.
///
/// Use `--normalize whitespace,typography,initials` to explicitly classify cosmetic
/// changes while retaining their raw values. Classification is disabled by default
/// and does not change equality or exit status.
///
/// Supply several output paths to write multiple formats from one comparison. Use
/// `--compact` for JSON without indentation, and `--locations` to add readable labels
/// under `report.locations.left` and `report.locations.right`, indexed by node path.
/// These labels are display metadata; the comparison and its node references remain
/// unchanged. HTML always shows readable labels alongside the precise paths.
///
/// When a document has page coordinates, as TEI parsed from a PDF does, JSON and
/// YAML outputs include `pages.left` and `pages.right`: the boxes on the pages of
/// each document's source where its nodes are, indexed by node path.
///
/// Exits with 0 when the documents are equal, 1 when they differ, and 2 on error.
#[derive(Debug, Parser)]
#[command(after_long_help = CLI_AFTER_LONG_HELP)]
pub struct Cli {
    /// The path of the left document
    left: PathBuf,

    /// The path of the right document
    ///
    /// May be in a different format to the left document.
    right: PathBuf,

    /// The paths of the output files
    ///
    /// Each output's format is inferred from its extension, unless `--to` is supplied.
    /// Both inputs are decoded and compared once, regardless of the number of outputs.
    /// If not supplied, or if "-", the report is written to `stdout`.
    outputs: Vec<PathBuf>,

    /// The format of the left document
    ///
    /// If not supplied, is inferred from the file extension.
    /// See `stencila formats list` for available formats.
    #[arg(long)]
    left_from: Option<String>,

    /// The format of the right document
    ///
    /// If not supplied, is inferred from the file extension.
    /// See `stencila formats list` for available formats.
    #[arg(long)]
    right_from: Option<String>,

    /// The format of the output
    ///
    /// If not supplied, is inferred from the extension of the output file:
    /// `.txt`, `.html`, `.json`, `.yaml` and `.yml` give a report about the
    /// comparison, and any other document extension gives `suggestions`. Defaults to
    /// `text` when writing to `stdout`. Applies to all output paths.
    #[arg(long, short)]
    to: Option<OutputFormat>,

    /// Open a side-by-side view of the comparison in a browser
    ///
    /// Opens each HTML output. With no outputs, or for `-`, writes HTML to a
    /// temporary file and opens that. At least one output must be HTML.
    #[arg(long)]
    view: bool,

    /// Only report counts, not individual differences
    ///
    /// Only applies to `text` and `html` output.
    #[arg(long)]
    summary: bool,

    /// Write JSON without indentation
    ///
    /// Requires at least one JSON output. Other output formats are unaffected.
    #[arg(long)]
    compact: bool,

    /// Include readable locations in JSON and YAML reports
    ///
    /// Adds `report.locations.left` and `report.locations.right` maps, keyed by node
    /// path (`$` for the root, `$/content/0` for a child). Labels are presentation
    /// metadata, not node identities. HTML reports always include readable locations.
    #[arg(long)]
    locations: bool,

    /// Action when there are losses decoding either input document
    #[arg(long, default_value = "warn")]
    input_losses: InputLosses,

    /// Only report differences matching this selector
    ///
    /// Repeatable. Only useful alongside a broader `--exclude`, because with nothing
    /// excluded every difference is already reported.
    #[arg(long, value_name = "SELECTOR", value_parser = parse_selector)]
    include: Vec<Selector>,

    /// Do not report differences matching this selector
    ///
    /// Repeatable. A selector is a property (`jatsRefType`), a property of one node type
    /// (`Figure.label`), a node type (`Link`), or `*` (or `all`) for everything. The most
    /// specific matching selector wins, whatever order they are given in, so
    /// `--exclude label --include Figure.label` reports figure labels and no others.
    ///
    /// Changes to `id` are never reported, and citation and internal link targets are
    /// reported only when they refer to different nodes, so neither needs excluding and
    /// `--include id` cannot restore them.
    #[arg(long, value_name = "SELECTOR", value_parser = parse_selector)]
    exclude: Vec<Selector>,

    /// Classify cosmetic differences using comma-separated normalization rules
    ///
    /// Rules: whitespace, typography, initials. Whitespace collapses runs, keeping
    /// any at the edges of Text.value as word boundaries, except beside a citation on
    /// both sides; typography folds curly quotes, dashes and ellipses. Both apply to Text.value and Person.givenNames.
    /// Initials equates dotted or space-separated initials in Person.givenNames
    /// (S.S and [S, S]), preserving case, accents and full names.
    ///
    /// Raw values and all differences are retained, with cosmetic changes marked
    /// explicitly in JSON/YAML and counted separately in reports. Alignment,
    /// equality and exit status are unchanged. Repeatable; disabled by default.
    #[arg(long, value_name = "RULES", value_delimiter = ',')]
    normalize: Vec<Normalization>,

    /// The maximum number of candidate cells that sequence alignment may use
    ///
    /// Increase this when comparing documents with very large collections of
    /// mutually unrecognizable siblings. Exceeding the budget is an error, rather
    /// than a silently approximated result.
    #[arg(long)]
    alignment_cell_budget: Option<usize>,
}

/// The format of the output of a comparison
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
#[value(rename_all = "lower")]
pub enum OutputFormat {
    /// A human-readable report
    Text,
    /// A side-by-side report as a self-contained HTML page
    Html,
    /// The comparison artifact as JSON
    Json,
    /// The comparison artifact as YAML
    Yaml,
    /// The left document with the right document's changes as suggestions
    ///
    /// A document rather than a report: the differences are woven into the left
    /// document as `Suggestion` and `Comment` nodes. Written in the format implied by
    /// the output path, defaulting to Stencila Markdown, which round-trips
    /// suggestions and comments natively.
    Suggestions,
}

/// What to do when decoding an input document loses information
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
#[value(rename_all = "lower")]
pub enum InputLosses {
    /// Warn about losses and continue
    Warn,
    /// Say nothing about losses
    Ignore,
    /// Abort without comparing
    Abort,
}

impl From<InputLosses> for LossesResponse {
    fn from(value: InputLosses) -> Self {
        match value {
            InputLosses::Warn => LossesResponse::Warn,
            InputLosses::Ignore => LossesResponse::Ignore,
            InputLosses::Abort => LossesResponse::Abort,
        }
    }
}

/// Whether the two compared documents were equal
///
/// Returned, rather than turned into an exit code here, so that mapping outcomes to
/// process exit statuses stays in one place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompareOutcome {
    Equal,
    Different,
}

pub static CLI_AFTER_LONG_HELP: &str = cstr!(
    "<bold><b>Examples</b></bold>
  <dim># Compare two documents in the terminal</dim>
  <b>stencila compare</> <g>before.smd</> <g>after.smd</>

  <dim># Compare documents in different formats</dim>
  <b>stencila compare</> <g>original.smd</> <g>roundtripped.docx</>

  <dim># Only report how many differences there are</dim>
  <b>stencila compare</> <g>before.smd</> <g>after.smd</> <c>--summary</>

  <dim># Classify cosmetic differences while preserving the original values</dim>
  <b>stencila compare</> <g>before.jats.xml</> <g>after.jats.xml</> <c>--normalize</> <g>whitespace,typography,initials</>

  <dim># Open a side-by-side view of the comparison in a browser</dim>
  <b>stencila compare</> <g>before.smd</> <g>after.smd</> <c>--view</>

  <dim># Write the side-by-side view to a HTML file, without opening it</dim>
  <b>stencila compare</> <g>before.smd</> <g>after.smd</> <g>comparison.html</>

  <dim># Write the comparison artifact as JSON to stdout</dim>
  <b>stencila compare</> <g>before.smd</> <g>after.smd</> <c>--to</> <g>json</>

  <dim># Write the comparison artifact to a file</dim>
  <b>stencila compare</> <g>before.smd</> <g>after.smd</> <g>comparison.yaml</>

  <dim># Write JSON and HTML from one comparison, with readable locations in the JSON</dim>
  <b>stencila compare</> <g>before.smd</> <g>after.smd</> <g>comparison.json</> <g>comparison.html</> <c>--locations --compact</>

  <dim># Ignore differences that are only about labels</dim>
  <b>stencila compare</> <g>before.smd</> <g>after.jats.xml</> <c>--exclude</> <g>label</>

  <dim># Ignore labels everywhere except on figures</dim>
  <b>stencila compare</> <g>before.smd</> <g>after.jats.xml</> <c>--exclude</> <g>label</> <c>--include</> <g>Figure.label</>

  <dim># Ignore everything about links, and JATS reference types anywhere</dim>
  <b>stencila compare</> <g>before.smd</> <g>after.jats.xml</> <c>--exclude</> <g>Link</> <c>--exclude</> <g>jatsRefType</>

  <dim># Report nothing but heading differences</dim>
  <b>stencila compare</> <g>before.smd</> <g>after.smd</> <c>--exclude</> <g>all</> <c>--include</> <g>Heading</>

  <dim># Override the format of an input document</dim>
  <b>stencila compare</> <g>before.txt</> <g>after.smd</> <c>--left-from</> <g>smd</>

  <dim># Write the changes into the first document as suggestions and comments</dim>
  <b>stencila compare</> <g>before.smd</> <g>after.smd</> <g>merged.smd</>

  <dim># Same, printed as Stencila Markdown</dim>
  <b>stencila compare</> <g>before.smd</> <g>after.smd</> <c>--to</> <g>suggestions</>
"
);

impl Cli {
    pub async fn run(self) -> Result<CompareOutcome> {
        let Self {
            left,
            right,
            outputs,
            left_from,
            right_from,
            to,
            view,
            summary,
            compact,
            locations,
            input_losses,
            include,
            exclude,
            normalize,
            alignment_cell_budget,
        } = self;

        // Validate everything that can be validated without touching document
        // content, so that an unusable invocation fails before any decoding
        let destinations = Destination::resolve_many(&outputs, to, view)?;
        if summary
            && !destinations.iter().any(|destination| {
                matches!(destination.format, OutputFormat::Text | OutputFormat::Html)
            })
        {
            bail!("The `--summary` option requires a `text` or `html` output");
        }
        if compact
            && !destinations
                .iter()
                .any(|destination| destination.format == OutputFormat::Json)
        {
            bail!("The `--compact` option requires a `json` output");
        }
        if locations
            && !destinations.iter().any(|destination| {
                matches!(destination.format, OutputFormat::Json | OutputFormat::Yaml)
            })
        {
            bail!("The `--locations` option requires a `json` or `yaml` output");
        }
        check_input(&left, Side::Left)?;
        check_input(&right, Side::Right)?;
        for destination in &destinations {
            destination.check_not_input(&left, &right)?;
        }

        let (left_node, left_pages) =
            decode(&left, left_from.as_deref(), Side::Left, input_losses).await?;
        let (right_node, right_pages) =
            decode(&right, right_from.as_deref(), Side::Right, input_losses).await?;

        let mut options = CompareOptions::default();
        if let Some(budget) = alignment_cell_budget {
            if budget == 0 {
                bail!("The `--alignment-cell-budget` option must be greater than zero");
            }
            options.alignment_cell_budget = budget;
        }
        options.filter = DifferenceFilter { include, exclude };
        options.normalize = normalize.into_iter().collect();

        let comparison = compare_with_options(&left_node, &right_node, &options)?;

        // Render fully before writing anything, so that a rendering or serialization
        // failure never leaves a partial output behind
        let left_label = left.display().to_string();
        let right_label = right.display().to_string();
        let left_snapshot = Snapshot {
            node: &left_node,
            label: &left_label,
        };
        let right_snapshot = Snapshot {
            node: &right_node,
            label: &right_label,
        };

        // The merged document is what the overlay renders and what `suggestions`
        // writes, so it is built once, only when one of them needs it
        let merged = if destinations.iter().any(|destination| {
            matches!(
                destination.format,
                OutputFormat::Html | OutputFormat::Suggestions
            )
        }) {
            Some(
                merge_comparison_with_options(
                    &left_node,
                    &right_node,
                    &comparison,
                    &MergeOptions::default(),
                )
                .wrap_err("Unable to merge the two documents")?,
            )
        } else {
            None
        };

        if let Some(merged) = &merged {
            report_unrepresentable(merged.report());
        }

        // The page regions are only in the comparison artifact, so are only
        // related to the nodes when it is serialized
        let serialized = destinations.iter().any(|destination| {
            matches!(destination.format, OutputFormat::Json | OutputFormat::Yaml)
        });
        let artifact = ComparisonArtifact {
            comparison: &comparison,
            pages: serialized
                .then(|| PageRegions::new(&left_node, &left_pages, &right_node, &right_pages))
                .transpose()?
                .flatten(),
            report: locations
                .then(|| ReportMetadata::new(&comparison, left_snapshot, right_snapshot))
                .transpose()?,
        };

        // Render and encode every output before writing any of them, so that a failure
        // to produce one leaves all of them untouched. Each file is then replaced
        // atomically; the set of output files is not a transaction.
        let mut rendered = Vec::with_capacity(destinations.len());
        for destination in &destinations {
            let output = match destination.format {
                OutputFormat::Text => Rendered::Content(text_report(
                    &comparison,
                    left_snapshot,
                    right_snapshot,
                    summary,
                )?),
                OutputFormat::Html => {
                    let Some(merged) = &merged else {
                        bail!("The merged document was not built for HTML output")
                    };
                    Rendered::Content(html_report_with_overlay(
                        &comparison,
                        left_snapshot,
                        right_snapshot,
                        summary,
                        merged.node(),
                        artifact.report.as_ref().map(|report| &report.locations),
                    )?)
                }
                OutputFormat::Json => {
                    let mut json = if compact {
                        serde_json::to_string(&artifact)
                    } else {
                        serde_json::to_string_pretty(&artifact)
                    }
                    .wrap_err("Unable to serialize the comparison as JSON")?;
                    json.push('\n');
                    Rendered::Content(json)
                }
                OutputFormat::Yaml => {
                    let mut yaml = serde_yaml::to_string(&artifact)
                        .wrap_err("Unable to serialize the comparison as YAML")?;
                    if !yaml.ends_with('\n') {
                        yaml.push('\n');
                    }
                    Rendered::Content(yaml)
                }
                OutputFormat::Suggestions => {
                    let Some(merged) = &merged else {
                        bail!("The merged document was not built for suggestions output")
                    };
                    match destination.path.as_deref() {
                        Some(path) => {
                            Rendered::Encoded(encode_suggestions_beside(merged.node(), path).await?)
                        }
                        None => Rendered::Content(encode_suggestions(merged.node()).await?),
                    }
                }
            };
            rendered.push(output);
        }
        for (destination, output) in destinations.iter().zip(rendered) {
            match output {
                Rendered::Content(content) => destination.write(&content)?,
                Rendered::Encoded(temporary) => {
                    if let Some(path) = destination.path.as_deref() {
                        temporary.persist(path).map_err(|error| error.error)?;
                    }
                }
            }
        }
        for destination in &destinations {
            destination.open()?;
        }

        Ok(if comparison.is_equal() {
            CompareOutcome::Equal
        } else {
            CompareOutcome::Different
        })
    }
}

/// An output produced in full, but not yet written to its destination
enum Rendered {
    /// Text to write
    Content(String),

    /// A document already encoded to a temporary file beside its destination
    Encoded(TempPath),
}

/// The original comparison, optionally accompanied by derived presentation metadata
#[derive(Serialize)]
struct ComparisonArtifact<'comparison> {
    #[serde(flatten)]
    comparison: &'comparison Comparison,
    #[serde(skip_serializing_if = "Option::is_none")]
    pages: Option<PageRegions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    report: Option<ReportMetadata>,
}

/// Where the occurrences of each side are on the pages of its source
///
/// Only for sources that have pages, such as TEI with coordinates from the PDF
/// it was parsed from. Keyed by node path, as `report.locations` is, so that a
/// box on a page can be related to the occurrences of the comparison.
#[derive(Serialize)]
struct PageRegions {
    left: BTreeMap<String, Vec<PageRegion>>,
    right: BTreeMap<String, Vec<PageRegion>>,
}

/// The boxes on pages of an occurrence, or of a part of it
#[derive(Serialize)]
struct PageRegion {
    #[serde(skip_serializing_if = "Option::is_none")]
    part: Option<String>,
    boxes: Vec<PageBox>,
}

impl PageRegions {
    /// Relate the page maps of each side to the paths of their nodes, unless
    /// neither side has pages
    fn new(
        left: &Node,
        left_pages: &PageMap,
        right: &Node,
        right_pages: &PageMap,
    ) -> Result<Option<Self>> {
        if left_pages.is_empty() && right_pages.is_empty() {
            return Ok(None);
        }

        Ok(Some(Self {
            left: Self::side(left, left_pages)?,
            right: Self::side(right, right_pages)?,
        }))
    }

    fn side(node: &Node, pages: &PageMap) -> Result<BTreeMap<String, Vec<PageRegion>>> {
        let mut regions = BTreeMap::<String, Vec<PageRegion>>::new();
        if pages.is_empty() {
            return Ok(regions);
        }

        let paths = node_paths(node)?;
        for entry in pages.entries() {
            let Some(path) = paths.get(&entry.node_id) else {
                continue;
            };
            let key = if path.is_empty() {
                "$".to_string()
            } else {
                format!("$/{path}")
            };
            regions.entry(key).or_default().push(PageRegion {
                part: entry.part.clone(),
                boxes: entry.boxes.clone(),
            });
        }
        Ok(regions)
    }
}

/// Whether an extension names a format a document can be written in
///
/// `Format::from_name` falls back to `Format::Other` for anything it does not
/// recognise, so an unrecognised extension has to be excluded explicitly. Doing so
/// keeps a mistyped extension an argument error rather than a request to write
/// suggestions in a format nothing can encode.
fn is_document_format(extension: &str) -> bool {
    stencila_codecs::to_path_is_supported(Path::new(&format!("document.{extension}")))
}

/// Encode the merged document in the format implied by the output path
///
/// Stencila Markdown by default, because it is the format that round-trips suggestions
/// and comments natively: a merged document written as `.smd` decodes back to the same
/// tree, which is what makes the output a document rather than a rendering of one.
async fn encode_suggestions(node: &Node) -> Result<String> {
    let options = EncodeOptions {
        format: Some(Format::Smd),
        // The merge produced the suggestions, so an encoder must not resolve them away
        render: Some(false),
        ..Default::default()
    };

    let mut content = stencila_codecs::to_string(node, Some(options))
        .await
        .wrap_err("Unable to encode the merged document")?;
    if !content.ends_with('\n') {
        content.push('\n');
    }

    Ok(content)
}

/// Encode a suggestions document for a path, including binary document formats
///
/// Encodes to a temporary file beside the path, for the caller to persist once every
/// output has been produced.
async fn encode_suggestions_beside(node: &Node, path: &Path) -> Result<TempPath> {
    let format = Format::from_path(path);
    let options = EncodeOptions {
        format: Some(format),
        render: Some(false),
        ..Default::default()
    };

    let dir = match path.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir,
        _ => Path::new("."),
    };
    let suffix = path
        .extension()
        .map(|extension| format!(".{}", extension.to_string_lossy()))
        .unwrap_or_default();
    let temporary = tempfile::Builder::new()
        .prefix(".stencila-comparison-")
        .suffix(&suffix)
        .tempfile_in(dir)
        .wrap_err_with(|| {
            format!(
                "Unable to create a temporary file in `{dir}`",
                dir = dir.display()
            )
        })?
        .into_temp_path();

    let written = stencila_codecs::to_path(node, &temporary, Some(options))
        .await
        .wrap_err("Unable to encode the merged document")?;
    if !written {
        bail!("Encoding the merged document was cancelled")
    }

    Ok(temporary)
}

/// Say what the merge could not express
///
/// A reorder or a move pairs the occurrence on both sides, so no suggestion can carry
/// it, and a right-only list item has no slot that accepts one. Those differences are
/// still in the report and the comments, but they are not in the suggestions, and a
/// caller who accepts every suggestion should know that beforehand rather than
/// discover it by diffing the result.
fn report_unrepresentable(report: &MergeReport) {
    let count = report.unrepresentable.len();
    if count == 0 {
        return;
    }

    message(&format!(
        "⚠️ {count} difference{plural} could not be expressed as a suggestion, and {is} described in comments only",
        plural = if count == 1 { "" } else { "s" },
        is = if count == 1 { "is" } else { "are" },
    ));
}

/// Parse a filter selector, reporting schema mistakes as argument errors
///
/// Parsed here rather than after decoding, so that a misspelled node type or property
/// fails before either document is read.
fn parse_selector(text: &str) -> Result<Selector, String> {
    text.parse::<Selector>().map_err(|error| error.to_string())
}

/// Check that an input path is an existing file
fn check_input(path: &Path, side: Side) -> Result<()> {
    if !path.exists() {
        bail!(
            "The {side} document does not exist: {path}",
            path = path.display()
        );
    }
    if path.is_dir() {
        bail!(
            "The {side} document is a directory: {path}",
            path = path.display()
        );
    }

    Ok(())
}

/// Decode one side of the comparison
async fn decode(
    path: &Path,
    from: Option<&str>,
    side: Side,
    losses: InputLosses,
) -> Result<(Node, PageMap)> {
    let format = match from {
        Some(name) => Format::from_name(name),
        None => Format::from_path(path),
    };

    let options = DecodeOptions {
        codec: from.map(String::from),
        format: Some(format),
        // Do not record where the snapshot came from. Decoding otherwise stamps the
        // repository, path and commit of the source onto the document, which would
        // make two copies of the same content differ merely by being two files.
        reproducible: Some(false),
        // Losses are responded to here, rather than by the codec, so that they can
        // be labelled with the side they came from
        losses: LossesResponse::Ignore,
        ..Default::default()
    };

    let (node, .., info) = stencila_codecs::from_path_with_info(path, Some(options))
        .await
        .wrap_err_with(|| {
            format!(
                "Unable to decode the {side} document: {path}",
                path = path.display()
            )
        })?;

    if !info.losses.is_empty() {
        info.losses.respond(
            format!(
                "While decoding the {side} document `{path}`",
                path = path.display()
            ),
            losses.into(),
        )?;
    }

    Ok((node, info.page_map))
}

/// Where, and in what format, to write the comparison
#[derive(Debug)]
struct Destination {
    /// The file to write to, or `None` for `stdout`
    path: Option<PathBuf>,

    /// The format to write
    format: OutputFormat,

    /// Whether to open the written file in a browser
    open: bool,
}

impl Destination {
    /// Resolve and validate all destinations before decoding or writing anything
    fn resolve_many(
        outputs: &[PathBuf],
        to: Option<OutputFormat>,
        view: bool,
    ) -> Result<Vec<Self>> {
        if outputs.is_empty() {
            return Ok(vec![Self::resolve(None, to, view)?]);
        }
        if outputs
            .iter()
            .filter(|output| output.as_path() == Path::new("-"))
            .count()
            > 1
        {
            bail!("An output destination was supplied more than once: -");
        }

        let mut destinations = Vec::<Self>::with_capacity(outputs.len());
        for output in outputs {
            // `-` stands for an omitted output however many outputs there are, so with
            // `--view` it is an HTML view in a temporary file, as it is alone
            let destination = if output.as_path() == Path::new("-") {
                Self::resolve(Some(output), to, view)?
            } else {
                let mut destination = Self::resolve(Some(output), to, false)?;
                destination.open = view && destination.format == OutputFormat::Html;
                destination
            };
            for previous in &destinations {
                let duplicate = match (&previous.path, &destination.path) {
                    (Some(first), Some(second)) => same_file(first, second),
                    (None, None) => true,
                    _ => false,
                };
                if duplicate {
                    bail!(
                        "An output destination was supplied more than once: {}",
                        output.display()
                    );
                }
            }
            destinations.push(destination);
        }
        if view && !destinations.iter().any(|destination| destination.open) {
            bail!("The `--view` option requires an `html` output");
        }
        Ok(destinations)
    }

    /// Resolve the output destination and format from the arguments
    fn resolve(output: Option<&Path>, to: Option<OutputFormat>, view: bool) -> Result<Self> {
        let mut path = match output {
            Some(path) if path != Path::new("-") => Some(path.to_path_buf()),
            _ => None,
        };

        let format = match (to, path.as_deref()) {
            (Some(format), ..) => format,
            (None, None) => {
                if view {
                    OutputFormat::Html
                } else {
                    OutputFormat::Text
                }
            }
            (None, Some(path)) => match path
                .extension()
                .map(|extension| extension.to_string_lossy().to_lowercase())
                .as_deref()
            {
                Some("txt") => OutputFormat::Text,
                Some("html" | "htm") => OutputFormat::Html,
                Some("json") => OutputFormat::Json,
                Some("yaml" | "yml") => OutputFormat::Yaml,
                // A recognised document format means the output is the merged
                // document rather than a report about it. An unrecognised extension
                // stays an error, so that a typo is not silently taken for a request
                // to write suggestions.
                Some(extension) if is_document_format(extension) => OutputFormat::Suggestions,
                _ => bail!(
                    "Unable to infer the output format from `{path}`; use `--to` to specify `text`, `html`, `json`, `yaml` or `suggestions`",
                    path = path.display()
                ),
            },
        };

        if view {
            if format != OutputFormat::Html {
                bail!("The `--view` option is only supported for `html` output");
            }
            // A browser can only open a file, so a view that was not given an
            // output path gets a temporary one
            if path.is_none() {
                path = Some(temporary_view_path());
            }
        }

        if let Some(path) = path.as_deref()
            && path.is_dir()
        {
            bail!(
                "The output path is a directory: {path}",
                path = path.display()
            );
        }

        Ok(Self {
            path,
            format,
            open: view,
        })
    }

    /// Check that the output would not overwrite either input document
    fn check_not_input(&self, left: &Path, right: &Path) -> Result<()> {
        let Some(path) = self.path.as_deref() else {
            return Ok(());
        };

        for (input, side) in [(left, Side::Left), (right, Side::Right)] {
            if same_file(path, input) {
                bail!(
                    "The output path is the same as the {side} document: {path}",
                    path = path.display()
                );
            }
        }

        Ok(())
    }

    /// Write the rendered content
    ///
    /// File destinations are written to a temporary file in the same directory and
    /// renamed, so that a failed write never truncates an existing file.
    #[allow(clippy::print_stdout)]
    fn write(&self, content: &str) -> Result<()> {
        let Some(path) = self.path.as_deref() else {
            let mut stdout = std::io::stdout().lock();
            stdout.write_all(content.as_bytes())?;
            stdout.flush()?;
            return Ok(());
        };

        let dir = match path.parent() {
            Some(dir) if !dir.as_os_str().is_empty() => dir.to_path_buf(),
            _ => PathBuf::from("."),
        };

        let mut file = tempfile::NamedTempFile::new_in(&dir).wrap_err_with(|| {
            format!(
                "Unable to create a temporary file in `{dir}`",
                dir = dir.display()
            )
        })?;
        file.write_all(content.as_bytes())?;
        file.flush()?;
        file.persist(path).map_err(|error| error.error)?;

        Ok(())
    }

    /// Open the written file in a browser, if the view was asked for
    ///
    /// The path is always reported, so that the view is still reachable when no
    /// browser can be launched.
    fn open(&self) -> Result<()> {
        if !self.open {
            return Ok(());
        }

        let Some(path) = self.path.as_deref() else {
            return Ok(());
        };

        let absolute = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let url = match Url::from_file_path(&absolute) {
            Ok(url) => url.to_string(),
            Err(..) => absolute.to_string_lossy().to_string(),
        };

        message!("Comparison view at {}", url);
        if let Err(error) = webbrowser::open(&url) {
            tracing::warn!("Unable to open the comparison view in a browser: {error}");
        }

        Ok(())
    }
}

/// A temporary path to write a comparison view to
///
/// Not created here: it is written by the same rename-into-place path as any other
/// output file. Deliberately not deleted afterwards, because the browser may not
/// have loaded it by the time this process exits.
fn temporary_view_path() -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();

    std::env::temp_dir().join(format!(
        "stencila-comparison-{pid}-{unique}.html",
        pid = std::process::id()
    ))
}

/// Whether two paths refer to the same file
///
/// For outputs that do not exist yet, resolve the parent directory instead. This
/// still catches aliases such as `report.json` and `./report.json`.
fn same_file(first: &Path, second: &Path) -> bool {
    fn resolve(path: &Path) -> PathBuf {
        if let Ok(path) = path.canonicalize() {
            return path;
        }
        if let Some(name) = path.file_name() {
            let parent = path
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            if let Ok(parent) = parent.canonicalize() {
                return parent.join(name);
            }
        }
        path.to_path_buf()
    }
    resolve(first) == resolve(second)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::path::PathBuf;

    use clap::Parser;
    use stencila_node_compare::{Comparison, compare};
    use stencila_node_type::{NodeProperty, NodeType};
    use stencila_schema::{Article, Block, Paragraph, shortcuts::t};

    use crate::Cli as TopLevelCli;

    use super::*;

    /// Parse a `stencila compare` command line into its arguments
    fn parse(args: &[&str]) -> Result<Cli, clap::Error> {
        Cli::try_parse_from(std::iter::once("compare").chain(args.iter().copied()))
    }

    fn article(blocks: Vec<Block>) -> Node {
        Node::Article(Article::new(blocks))
    }

    fn para(text: &str) -> Block {
        Block::Paragraph(Paragraph::new(vec![t(text)]))
    }

    #[test]
    fn parses_arguments_and_options() {
        let cli = parse(&[
            "left.smd",
            "right.docx",
            "out.json",
            "--left-from",
            "smd",
            "--right-from",
            "docx",
            "--to",
            "yaml",
            "--summary",
            "--input-losses",
            "abort",
            "--alignment-cell-budget",
            "42",
            "--exclude",
            "id",
            "--exclude",
            "Link.jatsRefType",
            "--include",
            "Figure.id",
        ])
        .unwrap();

        assert_eq!(cli.left, PathBuf::from("left.smd"));
        assert_eq!(cli.right, PathBuf::from("right.docx"));
        assert_eq!(cli.outputs, [PathBuf::from("out.json")]);
        assert_eq!(cli.left_from.as_deref(), Some("smd"));
        assert_eq!(cli.right_from.as_deref(), Some("docx"));
        assert_eq!(cli.to, Some(OutputFormat::Yaml));
        assert!(cli.summary);
        assert!(!cli.view);
        assert_eq!(cli.input_losses, InputLosses::Abort);
        assert_eq!(cli.alignment_cell_budget, Some(42));
        assert_eq!(
            cli.exclude,
            vec![
                Selector::Property(NodeProperty::Id),
                Selector::TypeProperty(NodeType::Link, NodeProperty::JatsRefType),
            ]
        );
        assert_eq!(
            cli.include,
            vec![Selector::TypeProperty(NodeType::Figure, NodeProperty::Id)]
        );
    }

    #[test]
    fn selectors_are_validated_against_the_schema() {
        // Accepted: each form of the grammar
        for selector in ["id", "Link.id", "Link", "*"] {
            assert!(
                parse(&["left.smd", "right.smd", "--exclude", selector]).is_ok(),
                "`{selector}` should be accepted"
            );
        }

        // Rejected before either document is read, rather than matching nothing
        for selector in ["", "Lnk", "jatsReftype", "Link.href", "Link.rowSpan"] {
            let error = parse(&["left.smd", "right.smd", "--exclude", selector])
                .expect_err("Expected an error")
                .to_string();
            assert!(error.contains("--exclude"), "for `{selector}`: {error}");
        }
    }

    #[test]
    fn defaults_are_terminal_first() {
        let cli = parse(&["left.smd", "right.smd"]).unwrap();

        assert!(cli.outputs.is_empty());
        assert_eq!(cli.to, None);
        assert!(!cli.view);
        assert!(!cli.summary);
        assert_eq!(cli.input_losses, InputLosses::Warn);
        assert_eq!(cli.alignment_cell_budget, None);
        assert!(cli.include.is_empty());
        assert!(cli.exclude.is_empty());
        assert!(cli.normalize.is_empty());
    }

    #[test]
    fn parses_and_validates_normalizations() -> Result<()> {
        let cli = parse(&[
            "left.smd",
            "right.smd",
            "--normalize",
            "whitespace,typography",
            "--normalize",
            "initials",
        ])?;
        assert_eq!(
            cli.normalize,
            [
                Normalization::Whitespace,
                Normalization::Typography,
                Normalization::Initials
            ]
        );
        for invalid in ["", "all", "whitespaces", "whitespace,unknown"] {
            assert!(parse(&["left.smd", "right.smd", "--normalize", invalid]).is_err());
        }
        Ok(())
    }

    #[test]
    fn requires_two_inputs() {
        assert!(parse(&[]).is_err());
        assert!(parse(&["left.smd"]).is_err());
    }

    #[test]
    fn is_wired_into_the_top_level_command() -> Result<()> {
        let cli = TopLevelCli::try_parse_from(["stencila", "compare", "a.smd", "b.smd"])?;
        assert!(matches!(cli.command, crate::Command::Compare(..)));
        Ok(())
    }

    #[test]
    fn infers_the_output_format_from_the_extension() {
        for (path, expected) in [
            ("report.txt", OutputFormat::Text),
            ("comparison.html", OutputFormat::Html),
            ("comparison.htm", OutputFormat::Html),
            ("comparison.json", OutputFormat::Json),
            ("comparison.yaml", OutputFormat::Yaml),
            ("comparison.yml", OutputFormat::Yaml),
            ("comparison.JSON", OutputFormat::Json),
        ] {
            let destination = Destination::resolve(Some(Path::new(path)), None, false).unwrap();
            assert_eq!(destination.format, expected, "for {path}");
            assert_eq!(destination.path.as_deref(), Some(Path::new(path)));
        }
    }

    #[test]
    fn defaults_to_text_on_stdout() {
        for output in [None, Some(Path::new("-"))] {
            let destination = Destination::resolve(output, None, false).unwrap();
            assert_eq!(destination.format, OutputFormat::Text);
            assert_eq!(destination.path, None);
        }
    }

    #[test]
    fn to_option_overrides_inference() {
        let destination = Destination::resolve(
            Some(Path::new("comparison.json")),
            Some(OutputFormat::Yaml),
            false,
        )
        .unwrap();
        assert_eq!(destination.format, OutputFormat::Yaml);

        let destination = Destination::resolve(None, Some(OutputFormat::Json), false).unwrap();
        assert_eq!(destination.format, OutputFormat::Json);
        assert_eq!(destination.path, None);
    }

    #[test]
    fn view_implies_html_in_a_temporary_file() {
        let destination = Destination::resolve(None, None, true).unwrap();
        assert_eq!(destination.format, OutputFormat::Html);
        assert!(destination.open);

        // Somewhere writable, not the working directory, and not yet created
        let path = destination.path.expect("Expected a path to view");
        assert_eq!(path.parent(), Some(std::env::temp_dir().as_path()));
        assert_eq!(
            path.extension()
                .map(|extension| extension.to_string_lossy()),
            Some("html".into())
        );
        assert!(!path.exists());

        // An explicit output path is viewed instead of a temporary one
        let destination = Destination::resolve(Some(Path::new("comparison.html")), None, true)
            .expect("Expected a destination");
        assert_eq!(
            destination.path.as_deref(),
            Some(Path::new("comparison.html"))
        );
        assert!(destination.open);
    }

    #[test]
    fn view_requires_html_output() {
        for (output, to) in [
            (None, Some(OutputFormat::Json)),
            (None, Some(OutputFormat::Text)),
            (Some(Path::new("comparison.yaml")), None),
        ] {
            let error = Destination::resolve(output, to, true)
                .expect_err("Expected an error")
                .to_string();
            assert!(error.contains("`--view`"), "{error}");
        }
    }

    #[test]
    fn html_is_only_opened_when_viewing() {
        let destination =
            Destination::resolve(Some(Path::new("comparison.html")), None, false).unwrap();
        assert_eq!(destination.format, OutputFormat::Html);
        assert!(!destination.open);
    }

    #[test]
    fn multiple_destinations_preserve_view_and_format_options() -> Result<()> {
        let outputs = [PathBuf::from("report.json"), PathBuf::from("report.html")];
        let destinations = Destination::resolve_many(&outputs, None, true)?;
        assert_eq!(destinations[0].format, OutputFormat::Json);
        assert!(!destinations[0].open);
        assert_eq!(destinations[1].format, OutputFormat::Html);
        assert!(destinations[1].open);
        let destinations = Destination::resolve_many(&outputs, Some(OutputFormat::Yaml), false)?;
        assert!(
            destinations
                .iter()
                .all(|destination| destination.format == OutputFormat::Yaml)
        );

        let destinations = Destination::resolve_many(&[PathBuf::from("-")], None, true)?;
        assert_eq!(destinations[0].format, OutputFormat::Html);
        assert!(destinations[0].open);
        assert!(destinations[0].path.is_some());

        // `-` means the same alongside other outputs as it does alone
        let outputs = [PathBuf::from("-"), PathBuf::from("report.json")];
        let destinations = Destination::resolve_many(&outputs, None, true)?;
        assert_eq!(destinations[0].format, OutputFormat::Html);
        assert!(destinations[0].open);
        assert!(destinations[0].path.is_some());
        assert_eq!(destinations[1].format, OutputFormat::Json);
        assert!(!destinations[1].open);
        let destinations = Destination::resolve_many(&outputs, None, false)?;
        assert_eq!(destinations[0].format, OutputFormat::Text);
        assert_eq!(destinations[0].path, None);
        assert!(
            Destination::resolve_many(
                &[PathBuf::from("-"), PathBuf::from("-")],
                Some(OutputFormat::Html),
                true
            )
            .is_err()
        );
        Ok(())
    }

    #[test]
    fn unknown_extensions_are_an_error() {
        assert!(Destination::resolve(Some(Path::new("comparison.qqq")), None, false).is_err());
        assert!(Destination::resolve(Some(Path::new("comparison")), None, false).is_err());
    }

    #[test]
    fn a_document_extension_writes_suggestions() -> Result<()> {
        // Not a report format, but a format a document can be written in, so the
        // output is the merged document rather than a report about the comparison
        for path in ["merged.smd", "merged.md", "merged.docx"] {
            let destination = Destination::resolve(Some(Path::new(path)), None, false)?;
            assert_eq!(
                destination.format,
                OutputFormat::Suggestions,
                "{path} should write suggestions"
            );
        }

        Ok(())
    }

    #[test]
    fn output_may_not_be_an_input() {
        let dir = tempfile::tempdir().unwrap();
        let left = dir.path().join("left.smd");
        let right = dir.path().join("right.smd");
        std::fs::write(&left, "One\n").unwrap();
        std::fs::write(&right, "Two\n").unwrap();

        let destination =
            Destination::resolve(Some(&left), Some(OutputFormat::Json), false).unwrap();
        assert!(destination.check_not_input(&left, &right).is_err());

        let destination =
            Destination::resolve(Some(&right), Some(OutputFormat::Json), false).unwrap();
        assert!(destination.check_not_input(&left, &right).is_err());

        let output = dir.path().join("comparison.json");
        let destination = Destination::resolve(Some(&output), None, false).unwrap();
        assert!(destination.check_not_input(&left, &right).is_ok());

        // Stdout is never an input
        let destination = Destination::resolve(None, None, false).unwrap();
        assert!(destination.check_not_input(&left, &right).is_ok());
    }

    #[tokio::test]
    async fn summary_conflicts_with_machine_formats() {
        for format in ["json", "yaml"] {
            let cli = parse(&["left.smd", "right.smd", "--summary", "--to", format]).unwrap();
            let error = cli.run().await.unwrap_err().to_string();
            assert!(error.contains("`--summary`"), "{error}");
        }
    }

    #[tokio::test]
    async fn missing_inputs_are_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let left = dir.path().join("left.smd");
        std::fs::write(&left, "One\n").unwrap();
        let missing = dir.path().join("missing.smd");

        let cli = parse(&[
            &left.to_string_lossy(),
            &missing.to_string_lossy(),
            "--to",
            "json",
        ])
        .unwrap();
        let error = cli.run().await.unwrap_err().to_string();
        assert!(error.contains("right document does not exist"), "{error}");

        let cli = parse(&[
            &missing.to_string_lossy(),
            &left.to_string_lossy(),
            "--to",
            "json",
        ])
        .unwrap();
        let error = cli.run().await.unwrap_err().to_string();
        assert!(error.contains("left document does not exist"), "{error}");

        // A directory is not a document
        let cli = parse(&[
            &dir.path().to_string_lossy(),
            &left.to_string_lossy(),
            "--to",
            "json",
        ])
        .unwrap();
        let error = cli.run().await.unwrap_err().to_string();
        assert!(error.contains("left document is a directory"), "{error}");
    }

    #[test]
    fn machine_output_round_trips_without_cli_metadata() {
        let left = article(vec![para("One")]);
        let right = article(vec![para("Two")]);
        let comparison = compare(&left, &right).unwrap();

        let json = serde_json::to_string_pretty(&comparison).unwrap();
        let from_json: Comparison = serde_json::from_str(&json).unwrap();
        assert_eq!(from_json, comparison);

        let yaml = serde_yaml::to_string(&comparison).unwrap();
        let from_yaml: Comparison = serde_yaml::from_str(&yaml).unwrap();
        assert_eq!(from_yaml, comparison);

        // No CLI envelope
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        let keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, ["formatVersion", "alignment", "differences"]);
    }
}
