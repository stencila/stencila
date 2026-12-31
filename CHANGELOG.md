# [3.0.0](https://github.com/stencila/stencila/compare/v2.19.0...v3.0.0) (2026-12-31)

Stencila 3.0 refocuses on core functionality: collaborating on executable document across a range of formats.

### Upgrading from 2.x

**Keep a copy of your original files before upgrading.** Stencila 3 reads older text and code values but discards character-level authorship and provenance. Node-level authors are preserved. Check for AI-specific nodes and review your configuration and automation before saving documents with 3.0.

* **Schema and bindings** — Use plain strings for text and code in place of `Cord` in Rust, Python and TypeScript. For example, write `"value": "Hello"` in JSON. Remove `provenance` from `--strip-scopes`. The schema no longer includes chats, instructions, prompts, agents, skills or workflows.
* **CLI and integrations** — The AI commands, terminal UI, MCP server, language server, browser editor and VS Code extension have been removed. The CLI also drops account and database commands, remote tracking, secrets management and keyring support.
* **Publishing** — Use `stencila outputs build` for configured local outputs. Stencila Cloud integration, cloud site controls, publishing to Ghost and Zenodo, and C2PA content credentials and signing have been removed.
* **Import** — PDF export remains available. PDF decoding, DOI lookup and built-in imports from Crossref, OpenAlex, arXiv, PubMed Central and Zenodo have been removed.

### Collaboration and comparison

* **Automerge** — Run `stencila convert report.smd report.automerge` and `stencila convert report.automerge report.json` to try the new format. Each export starts a new history. To retain history and merge concurrent edits in Rust, use `FromAutomerge::read` and `ToAutomerge::write` with the same `AutomergeDoc`. These traits replace `ReadNode` and `WriteNode` from `node-store`.
* **Editing** — Automerge saves are atomic. List edits preserve concurrent changes, Unicode text edits apply correctly, and document comparison recognizes unchanged items when siblings move.

### Document conversion

* **Jupyter and Markdown** — Keep cell source, execution counts, tracebacks, attachments and rich outputs when saving notebooks. Preserve fenced code, repeated footnotes, nested MyST directives and figure labels in Markdown.
* **Word and OpenDocument** — Retain DOCX styles, headers, footers and custom properties. Keep ODT images, citations, references and article metadata, and preserve the order of code outputs.
* **LaTeX and Pandoc** — Preserve equation labels, cross-references, bibliography settings and executable code. Pandoc conversions respect separate settings for displaying code and its output.
* **JATS and HTML** — Preserve more contributor details, references, formulas and MathML in scholarly articles. HTML import handles omitted end tags more reliably.

### Since alpha.3

Check scripts for the removed `stencila status`, `stencila secrets` and `stencila credentials` commands. Remove remote and cloud site settings from your configuration. Web assets now ship with Stencila. The restored stencila.org worker supports both versioned and unversioned schema and JSON-LD URLs.


# [3.0.0-alpha.3](https://github.com/stencila/stencila/compare/v3.0.0-alpha.2...v3.0.0-alpha.3) (2026-12-30)

This alpha adds Automerge file conversion and reduces the compiled size of the Rust schema. If you need character-level attribution, keep a copy of your original files before upgrading.

### Breaking changes

* **Text and code** — The schema and the TypeScript and Python bindings now use plain strings in place of `Cord`. For example, a text node now stores `"value": "Hello"`. Stencila can read older objects such as `"value": {"string": "Hello"}`, but discards character-level authorship and provenance. Node-level authors are preserved. Remove `provenance` from any `--strip-scopes` arguments.

* **Rust** — The `node-store` and `node-store-derive` crates are now `codec-automerge-trait` and `codec-automerge-derive`. Use `FromAutomerge` and `ToAutomerge` in place of `ReadNode` and `WriteNode`. The new `stencila-codec-automerge` crate enables the schema’s `automerge` feature automatically.

### Features

* **Automerge** — Convert documents with `stencila convert document.smd document.automerge` and `stencila convert document.automerge document.json`. Each export starts a new history. To retain earlier versions and merge concurrent edits, use `FromAutomerge::read` and `ToAutomerge::write` with the same Rust `AutomergeDoc`.

### Performance

* **Schema and HTML** — Shared implementations reduce the amount of compiled code for document types, patching and Automerge writes. HTML export now writes into one buffer, and the JSON reader uses a node’s type to select its decoder.

### Bug fixes

* **Automerge** — Actions now load correctly whether their `instrument` is a string or an object.


# [3.0.0-alpha.2](https://github.com/stencila/stencila/compare/v3.0.0-alpha.1...v3.0.0-alpha.2) (2026-12-29)

This alpha improves how much of a document survives conversion and editing, especially when you save it back to its original format.

### Bug fixes

* **Jupyter notebooks** — Preserve cell source, execution counts, error tracebacks, images and JSON output types. Keep attachments with their original cells and report more conversion losses.

* **Word and OpenDocument** — Retain DOCX styles, embedded data, custom property types and header and footer content when saving again. Preserve ODT images, citations, references and article metadata, and keep code outputs in order.

* **LaTeX** — Parse nested commands without changing comments or verbatim text. Preserve equation labels, citations, bibliography settings, executable code and images, along with authors and abstracts in standalone documents.

* **Pandoc** — Respect separate settings for showing code and its output. Retain appendices, table spans, author lists and abstracts, and keep LaTeX cross-references pointing to the correct labels.

* **JATS** — Preserve contributor names, collaboration members, correspondence notes and reference identifiers. Keep explicit list labels, recognize tables supplied as images and leave MathML intact when formatting XML.


# [3.0.0-alpha.1](https://github.com/stencila/stencila/compare/v2.19.0...v3.0.0-alpha.1) (2026-12-28)

This first 3.0 alpha focuses on document conversion, execution and collaboration. If your documents contain AI nodes or rely on the integrations listed below, test the upgrade on copies of your files.

### Breaking changes

* **Documents and APIs** — The document model and the Python and TypeScript bindings no longer include AI-specific types such as chats, instructions, prompts, agents, skills and workflows. The CLI no longer includes the AI commands, terminal UI, MCP server, LSP, account or database commands.

* **Editing and publishing** — This release removes the browser editor, VS Code extension, Stencila Cloud integration and publishing to Ghost and Zenodo. Use `stencila outputs build` to build configured outputs locally.

* **Import** — This release removes PDF decoding, DOI lookup and built-in imports from Crossref, OpenAlex, arXiv, PubMed Central and Zenodo. PDF export remains available.

### Bug fixes

* **JATS** — Preserve formula parts, TeX whitespace, license text and sub-articles that contain only an abstract. Avoid inferring publication years from unrelated numbers. Limit XML nesting and entity expansion, and restrict local media references to the article directory.

* **HTML and Markdown** — Preserve more text, metadata and structure when converting HTML, including documents with omitted end tags. Keep fenced code, repeated footnotes, nested MyST directives and figure labels intact, and map source ranges back to the original Markdown.

* **Collaboration** — Save Automerge documents atomically, preserve concurrent edits when list items change and handle edits to Unicode text correctly.


# [2.19.0](https://github.com/stencila/stencila/compare/v2.18.0...v2.19.0) (2026-10-28)


### Bug Fixes

* **JATS conversion:** Preserve more references, contributor names, affiliations, formulas, table alternatives, and article metadata when decoding, and report more unsupported content as conversion losses. Improve round-tripping of publication dates, article language and type, supplements, table images, and links to paragraphs and code.

* **GROBID TEI decoding:** Preserve more inline text, notes, sections, figure and table captions, references, contributor details, and header metadata. Invalid non-UTF-8 input now produces a clear error.

* **Document comparison:** Match author roles more accurately and avoid relying on shared identifiers when their text conflicts. Preserve page coordinates when citation groups are merged.


### Features

* **PDF page locations:** Preserve page coordinates from GROBID TEI as a page map. JSON and YAML output from `stencila compare` includes page regions indexed by node path when coordinates are available, making it possible to locate compared content in its source PDF.

* **Scholarly article metadata:** Decode and round-trip translated JATS abstracts, recognize funding statements as funding sections, and support more ORCID and CRediT role forms. TEI decoding now retains all abstracts, figure notes, and more reference details.



# [2.18.0](https://github.com/stencila/stencila/compare/v2.17.0...v2.18.0) (2026-10-26)

### Bug Fixes

* **JATS round-tripping:** Decode citations that reference several bibliography entries to citation groups that resolve against the reference list, and encode them back to a single `<xref>`. Preserve table cell content, boxed text captions, MathML namespaces and attribute values, and distinct back matter sections and reference lists.

* **PubMed Central downloads:** NCBI has retired the PMC FTP article datasets, which caused package downloads to fail and decoding to silently fall back to scraping HTML. Articles, media, and supplements are now fetched from the PMC Open Data bucket on AWS, with checksum verification and atomic cache updates. HTML pages cached while downloads were failing are upgraded when the article is available.

* **Document comparison:** Detect sibling reorders that are mixed with other changes or reconciled across nesting, and enforce depth limits when comparing dynamic values.

* **Compressed and decode-only formats:** Read `.gz` files as binary, and report unknown locations, rather than failing, for diagnostics in formats that cannot be encoded to.

### Features

* **GROBID TEI decoding:** Add a decoder for the full-text TEI that GROBID extracts from PDFs (as served, gzip compressed, by OpenAlex), supporting `.tei.xml` and `.tei.xml.gz` files. TEI is decoded to the same Stencila nodes as the equivalent JATS, including formulas as MathML, internal link targets, notes, and sentence boundaries, with unsupported content reported as conversion losses.

* **Media references in conversions:** Local media and supplement references are now rebased to the output location when exporting to JSON, YAML, CBOR, Markdown flavors, HTML, and LaTeX, so links continue to resolve wherever the output is written. JSON gains support for `--embed-media` and `--extract-media`, which copies referenced originals without resizing or transcoding. When decoding JATS from a file, graphic, media, and supplement links are resolved relative to the XML file, including extensionless links, with a preference for original, higher-resolution formats.

* **Retaining archive originals:** MECA archives now honor the media and supplement embedding options, as PMC packages do. When embedding is disabled, original media are retained in a directory beside the archive so references remain valid after extraction. Converting an archive file to JSON now keeps media and supplements as file references by default; use `--embed-media` and `--embed-supplements` for a self-contained JSON document.

# [2.17.0](https://github.com/stencila/stencila/compare/v2.16.0...v2.17.0) (2026-10-22)

### Bug Fixes

* **Comparison and merge reliability:** Match authors more accurately using ORCID identifiers and names, and avoid confusing people who share an email address or references whose numbering has changed. Suppress spurious differences for properties absent from both documents, preserve citation and internal link targets when merging, and avoid duplicate node IDs in copied content.

* **Content Credentials:** Preserve the distinction between opening an existing asset and creating a new one, including unsigned source ingredients. Avoid assigning unrelated execution timestamps to opening, placement, and watermark actions, and preserve the evidence and confidence recorded in imported credentials.

* **JATS contributors:** Inherit contributor roles from the enclosing contributor group when an individual role is missing or only identifies the contributor as a person or organization, improving imports from tools such as ScienceBeam.

* **Windows:** Restore Windows CLI builds by fixing a repository filename that prevented Windows checkouts.

### Features

* **Document comparison and review:** Generate documents containing suggestions and comments directly from `stencila compare`, including Stencila Markdown and DOCX output, with reporting for changes that cannot be represented as suggestions. HTML reports now include a merged-document view, and a single comparison can write several outputs at once. Add readable document locations in HTML and optional JSON/YAML report metadata with `--locations`, plus compact JSON output with `--compact`.

* **Semantic matching and cosmetic changes:** Recognize paragraph merges and splits and reconcile content across different section nesting. Treat renamed local IDs and cross-reference labels according to the nodes they identify. Optional `--normalize whitespace,typography,initials` rules classify cosmetic differences, including spacing around citations, while preserving original values, reported differences, and exit status. Python comparison APIs expose the same classification through a `normalize` argument.

* **Research objects and MIRA interchange:** Author claims, evidence, questions, protocols, and requests with typed relations in Markdown and the visual document editor. The editor adds research-object wrapping, slash-menu actions, persistent identifiers, and relation controls for local objects and external URIs. Import and export MIRA JSON-LD with rich OXA content, export `.mira.jsonld` graphs through `stencila graph`, and inspect authored relationships in a focused discourse view.

* **Graphs and provenance:** Represent explicit gaps in provenance coverage, relationship roles, and evidence attached to graph nodes, preserving them when importing signed Content Credentials. New relationship kinds distinguish resources made available, outputs found, and activity ordering from observed data flow. Interactive graphs display unstated confidence explicitly instead of treating it as certain.

* **Conversion service:** Add a private conversion protocol for trusted deployment workers, supporting bundled documents and media, including JATS and MECA inputs. Conversions retain source artifacts and return diagnostics and build metadata, with upload limits and deadlines covering streamed delivery.

### Breaking Changes

* **Python runtime dependency tracing:** Remove `--trace` from `stencila execute`, `stencila render`, and `stencila demo`, and `--no-runtime-evidence` from `stencila graph`. The in-process Python tracer and runtime cache reader have been removed. Existing `.stencila/cache/runtime` directories are ignored and can be deleted. Runtime observation now belongs to the Stencila lab execution runner; the `RuntimeAnalysis` graph evidence kind remains available for exported observations.

* **Schema defaults:** Remove the schema defaults that assumed graph evidence was `Certain` and actions had `CompletedActionStatus`. Integrations should set confidence and action status explicitly when known; generated Rust enum defaults are now `Low` and `PotentialActionStatus`, respectively.

# [2.16.0](https://github.com/stencila/stencila/compare/v2.15.0...v2.16.0) (2026-08-19)


### Bug Fixes

* **JATS and scholarly format round-tripping:** Preserve substantially more JATS content and metadata, including article and publication details, bibliographic references, typed cross-references, contributors, CRediT roles, awards, media, inline descendants, namespaced MathML, corresponding-author emails, and whitespace in mixed content. Conversion losses are now reported more accurately, and downloads from arXiv, openRxiv, and PubMed Central handle more identifiers and asset URLs.

* **Graphs and provenance:** Improve static I/O detection for Python, R, and Julia, filter irrelevant Python environments from runtime traces, and make graph containment, source metadata, dependency edges, labels, and DOT projections more accurate and less redundant.

* **Editing, figures, and document updates:** Preserve editor selections and block metadata, align list changes by node ID, and allow reliable patching of links, lists, tables, IDs, and code attributes. Fix subfigure label placement and figure layouts in PDF output, preserve IDs and claims in Markdown and Quarto, and resolve equation and section links during execution.

* **Agents, workflows, and the TUI:** Harden workflow tool failures, parallel fan-in, semantic output persistence, and comparison report synthesis. Improve agent context compaction and keep site preview control tokens on one line in the TUI.

### Features

* **Content Credentials:** Add C2PA Content Credentials for documents, figures, images, PDFs, and other exported research assets. Stencila can sign, inspect, and verify assets using local or Stencila Cloud signing, embed manifests where supported or emit sidecars, apply disclosure profiles and soft bindings, validate against trust lists, and carry source, execution environment, ingredient, AI-use, and per-asset provenance through export and publishing workflows.

* **Workspace graphs, lineage, and ASTRA:** Add `stencila graph` for building, viewing, and exporting workspace graphs as JSON, YAML, DOT, SVG, or PNG. Interactive graph views expose data flow, software dependencies, citations, reactivity, C2PA provenance, Git authorship, and evidence; static analysis covers Python, R, Julia, and MATLAB, with Python runtime dependency tracing. ASTRA workspace contracts, targets, scripts, evidence, and lineage are integrated into the same graph model.

* **Visual document editing:** Add a Tiptap-backed edit view with common block nodes and inline marks, native math editing, undo and redo history, inline Markdown shortcuts, and inspectors for node properties. The editor preserves structured Stencila metadata while providing a more direct rich-text editing experience.

* **Semantic document comparison:** Add `stencila compare` and Python comparison APIs for comparing document structure and values rather than raw text. Comparisons can span formats, produce terminal summaries or side-by-side HTML reports, export JSON or YAML artifacts, and include or exclude selected node types and properties.

* **Research formats and conversion:** Expand JATS round-tripping for publication metadata, references, contributors, roles, awards, cross-references, media, and MathML; add a GROBID-compatible JATS conversion endpoint; support MyST composite figures and explicit Markdown datatables; and extend OXA support with `oxa.yaml`, document metadata, and new research object schema types.

* **Agents and review workflows:** Add MIRA reviewer and annotator agents, an annotation review skill, and a parallel MIRA review workflow. A new reviewed software-delivery workflow, parallel branch timeouts, goal references, `xhigh` reasoning effort, Claude CLI policy forwarding, and an initial Claude plugin broaden agent-assisted authoring and software workflows.

* **Cloud, sites, and themes:** Migrate Stencila Cloud authentication from access-token terminology to API keys, using `STENCILA_API_KEY` while retaining `STENCILA_API_TOKEN` as a compatibility fallback. Add site-level Content Credentials configuration and credential details for published images, plus an HHMI theme and structured article metadata in web output.


### Breaking Changes

* **Schema execution dependencies:** Executable nodes no longer expose `executionDependencies` or `executionDependants`. The `ExecutionDependency`, `ExecutionDependant`, and related relation enum types have been removed; integrations should read dependency relationships from graph edges instead.


# [2.15.0](https://github.com/stencila/stencila/compare/v2.14.1...v2.15.0) (2026-05-03)

### Bug Fixes

* **Comments, suggestions, and document round-tripping:** Improve preservation of comments and suggestions across Markdown, Pandoc, and DOCX, including threaded DOCX replies, explicit parent IDs, author and date metadata, replacement suggestion content, and adjacent suggestion chains. Markdown encoding now handles non-SMD flavors more carefully, nested comment IDs are canonicalized, and comment/suggestion metadata is encoded more consistently.

* **GitHub pull request reviews:** Improve PR review export and update behavior by using more reliable anchors, better auth selection, safer retries, deduplication of pushed review items, clearer messaging, and fallback behavior when review paths cannot be resolved. Optional review comment content is now handled correctly.

* **Figures, themes, and web rendering:** Fix figure and subfigure rendering, caption ordering, mixed-aspect subfigure grids, figure HTML encoding, code chunk caption rendering, list spacing, callout leader positioning, and base theme asset paths. Theme and SVG component rendering received several legibility and color handling fixes, including better marker fill/stroke behavior and more robust light/dark styling.

* **Agents, models, TUI, and snap:** Make the snap tool more robust for screenshot and measurement capture, including deterministic output, better selector handling, large image resizing, and safer route/path detection. Agents now preserve streamed text when final response text is empty, guard oversized image attachments, support brace expansion in grep, and handle Anthropic image tool results correctly. The TUI now reports actual preview ports and improves file and command autocomplete behavior.

* **Cloud, remotes, and codecs:** Fix Google Docs mirror calls that require a workspace ID, preserve explicit comment parent IDs, and improve default citation style behavior after theme removal.


### Features

* **Figures and visual overlays:** Add figure layout support across the schema, Markdown and Pandoc codecs, execution engine, and web rendering. Figures and code chunk outputs can now use overlays, padding, default subfigure badges, theme-aware styling, automatic IDs for cross-referencing, and a small layout language for arranging subfigures. A new SVG component system adds reusable overlay elements such as brackets, halos, spotlights, markers, labels, and dimension annotations, with linting support for figure and SVG quality checks.

* **Comments, suggestions, and review workflows:** Add first-class round-tripping for comments and suggestions in Markdown and Pandoc, including comment author/date metadata, replacement suggestions via CriticMarkup, suggestion dates, and support for comment and suggestion node types in Pandoc output. The CLI gains suggestion accept, reject, and review options, and a new GitHub pull request push workflow can export document comments and suggestions as PR review activity.

* **Agents, skills, workflows, and visual QA:** Add image inspection, SVG linting, and screenshot/measurement capture tools for agents, plus new and improved skills and workflows for figure creation, figure review, site configuration, theme QA, parallel code review, and software delivery completion. Coding agents now expose more explicit manager routing instructions and a skill-listing tool, and the TUI supports inline goals when starting workflows with the tilde shortcut.

* **Sites, configuration, and Cloud:** Add a built-in specimen page to the site render pipeline for theme and layout review, sitemap configuration, a `config show` command with YAML output by default, and site configuration creation guidance through skills and workflows. Cloud support now includes temporary workspace assets, workspace object snapshots, and workspace links.

* **Formats, web, and node metadata:** Add node URL support for additional embedding schemes, clean Markdown encode mode, automatic figure/table/supplement IDs, `Figure.layout`, `CodeBlock.isDemo`, `CodeBlock.content`, `Boundary`, `Comment.startLocation`, `Comment.endLocation`, suggestion type variants, `Suggestion.datePublished`, and higher-precision date properties on creative work types. Web rendering gains SMD syntax highlighting, code chunk output overlays, and improved Prism highlighting.


### Performance Improvements

* **TUI:** Cache agent and workflow discovery results for autocomplete, skip repeated filesystem work on each keystroke, and add TTL expiration for file autocomplete caches to keep interactive command entry responsive.

### Breaking Changes

* **CLI, database, and editor tooling:** Remove the legacy Kuzu/DocsQL workflow, including the query command, DocsQL format mapping, database execution hooks, generated Kuzu schema output, and database syntax support in the LSP, Web, and VSCode tooling. Projects using those experimental database features should move to the current document, site, and remote review workflows.


# [2.14.1](https://github.com/stencila/stencila/compare/v2.14.0...v2.14.1) (2026-03-27)


### Features

* **Sites & Web:** Fix site logo rendering by replacing the CSS background-image approach with native `<picture>`/`<source>` elements, resolving issues with image paths being resolved against the CDN origin instead of the document origin. Dark mode and viewport breakpoints are now handled natively, with a JS fallback only for explicit color scheme overrides. Fix dark mode `dark:` variant not working due to a class-vs-attribute selector mismatch with the `data-color-scheme` attribute. Use consistent card colors on the landing page, fixing harsh appearance in dark mode.

* **Web:** Raise the Vite build target to ES2020 to support BigInt literals used by dependencies, and update web dependencies. Migrate web asset URLs from stencila.io to stencila.dev.

* **Sites:** Add a `--dev` flag to `stencila site push` for testing unreleased web asset changes on pushed sites without cutting a versioned release. Add and document site redirects with per-directory `_redirect.json` support, status code guidance, and precedence rules.

* **TUI:** Fix a type inference ambiguity on Windows caused by conflicting `FromIterator` implementations, which prevented compilation on Windows CI.

* **Docker:** Fixes to the Dockerfile.

* **Markdown codec:** Correct icon tests to expect `None` for unset `decorative` field, aligning with codebase conventions for `Option<bool>` schema fields.



# [2.14.0](https://github.com/stencila/stencila/compare/v2.13.0...v2.14.0) (2026-03-25)


### Features

* **Terminal UI:** A new terminal-based user interface (`stencila tui`) for interactive AI-assisted development. Includes multi-agent chat sessions with inline Markdown rendering, word wrapping, and thinking indicators. Supports shell mode (Ctrl+S or `!` prefix), file and command autocomplete with fish-style ghost text, `#agent-name` inline mentions for quick agent switching, interview-based interactions with keyboard navigation, workflow mode with stage-by-stage progress display, CLI slash commands with ANSI rendering, and input history with prefix-filtered navigation.

* **Skills:** A skills system that decouples reusable AI task definitions from workflow orchestration. Skills are detected from multiple sources and can be assigned to single-skill agents. Includes built-in skills for software planning, design, implementation, test creation, test execution, test review, code review, refactoring, theme creation, theme review, and workflow/agent/skill creation and review.

* **Agents:** A comprehensive AI agent framework with configurable agents for software development tasks. Agents have tool access (file read/write, grep, shell execution, web fetch), tool guards for security (shell, file, and web guards with audit logging), context budget controls with proactive compaction, and provider-aware model routing with multi-model sizing. Includes built-in agents for management, software planning, design, implementation, testing, refactoring, and code review. Agent sessions support persistence with checkpoint save/resume, soft-abort, and automatic retry with exponential backoff for transient LLM errors. Supports CLI-based agent providers (Claude Code, Codex) alongside API-based providers.

* **Workflows:** A workflow engine powered by the new `attractor` crate for orchestrating multi-step AI pipelines defined as DOT graphs. Features include human-in-the-loop gates with auto-approve timeouts, dynamic parallel fan-out, session pooling with turn limits, SQLite-backed state persistence for pause/resume, shell and prompt handlers with variable expansion, and workflow composition via child workflows. Ships with built-in workflows for software delivery (TDD), iterative design, planning, refactoring, skill/agent/workflow creation, and theme creation with creator-reviewer patterns. Includes `workflows run`, `workflows runs`, and `workflows resume` CLI commands.

* **Interviews:** A structured interview framework for gathering user input during agent sessions and workflow execution. Supports multi-question interviews with conditional logic (`show_if`, `finish_if`), multiple question types (text, select, multiselect), durable persistence of pending interviews, and configurable timeouts with auto-approve. Available through CLI, TUI, and WebSocket interfaces.

* **MCP:** Add Model Context Protocol (MCP) support with HTTP and stdio transports, a live server connection pool, and CLI commands for managing MCP servers (`mcp add`, `mcp remove`, `mcp codemode`). Agents can use MCP tools with per-agent `allowedMcpServers` filtering.

* **Codemode:** Generate TypeScript declarations from MCP tool schemas, enabling type-safe tool usage in code execution contexts.

* **Models:** A new unified LLM client (`models3` crate) implementing a multi-provider architecture with support for OpenAI (including Responses API), Anthropic, Google Gemini, Mistral, DeepSeek, and Ollama. Features include streaming with SSE parsing, reasoning/thinking token support, automatic retry with exponential backoff, model catalog with computed aliases, model size classification, and auth-type-aware routing with CLI provider fallback. Adds `models list` with `--live` flag, aliases column, and model size display.

* **OXA codec:** Add a new codec for encoding and decoding documents in the OXA format, with direct type mapping, generic fallback encoding for unmapped block types, and encoding/decoding loss tracking.

* **AT Protocol codec:** Add support for encoding documents to AT Protocol (Bluesky) JSON format.

* **Schema:** Add `Icon` node type with Markdown support. Add `Agent`, `Skill`, and `Workflow` schema types. Add `isContinuation` property to `Island` for LaTeX `\ContinuedFloat` support.

* **Sites:** Add main content layout configuration and use glide content swap for live reload instead of full page refresh. Add `site.labels` for custom navigation labels.

* **Markdown codec:** Decode mermaid, graphviz, and dot code blocks as executable `CodeChunk` nodes. Preserve code block IDs in Markdown output.

* **CLI:** Add `db init` command for local database initialization. Add workspace database sync with history and safety commands. Add installer script for unreleased main CLI builds.

* **Auth:** Add OAuth crate for direct OAuth flows. Support Claude Code and Codex CLI credential detection for seamless authentication with API providers.


### Bug Fixes

* **Agents:** Fix context-length error classification with automatic history compaction. Preserve thinking blocks in multi-turn reasoning conversations. Fix tool call argument display, `apply_patch` execution, `edit_file` round-trip newline preservation, and scoped grep path parsing. Prevent empty text content blocks in Anthropic requests and handle malformed tool-call arguments gracefully.

* **Models:** Fix OpenAI tool use translation, interleaved streamed tool-call deltas, and Responses API `call_id` handling. Salvage JSON from garbled tool-call arguments in reasoning models. Preserve Gemini `thoughtSignature` for multi-turn tool calling and fix early `finishReason` in Gemini streams. Use idle timeout instead of wall-clock timeout for streaming with a 300s default. Strip unsupported schema fields from Gemini tool parameters.

* **TUI:** Fix scroll behavior during streaming, input line wrapping, multiline input with Shift+Enter, and Unicode width calculation for word wrapping. Improve Markdown table rendering with horizontal borders and styled cell content. Fix agent session recovery on closed-session errors and soft-abort to keep sessions usable.

* **Workflows:** Fix thread reuse, goal passing to child workflows, context writability, and parallel fan-in detection. Handle cancelled workflow runs as resumable. Prevent SQLite deadlocks during resume and artifact storage.

* **LaTeX codec:** Support biblatex citation commands, extract equation labels for refs, and skip auto-wrapping islands inside manual island environments.

* **Markdown codec:** Parse dollar signs inside backticks as code rather than math delimiters.

* **Web:** Preserve styled content across glide navigation. Fix module declarations and root attribute ordering in HTML codec.



# [2.13.0](https://github.com/stencila/stencila/compare/v2.12.0...v2.13.0) (2026-02-02)


### Features

* **Sites:** This release introduces a comprehensive site layout system with configurable components including navigation menus, sidebar trees, table-of-contents, breadcrumbs, previous/next navigation, and footer elements. Layout presets allow quick configuration of common patterns, with support for region overrides and responsive sidebars. The new "glide" navigation provides smooth view transitions when navigating between pages with link prefetching for improved performance.

* **Sites:** Add full-text search with fuzzy matching, quoted phrase support, and smart ranking with adjacency bonuses. Search results integrate with site navigation and highlight matching content on the target page.

* **Sites:** Add site review feature allowing collaborators to select text and leave comments on any page. Reviews can be shared via URL and include support for media objects, with a UI for managing review items across pages.

* **Sites:** Add access control configuration for restricting site visibility, with corresponding UI rendering. Add auto-index generation for routes and support for `_redirect.json` files.

* **CLI:** Enable pulling of Google Docs and Microsoft 365 documents not originally created by Stencila, expanding remote document workflow options ([e933c8d](https://github.com/stencila/stencila/commit/e933c8da94), [9602e94](https://github.com/stencila/stencila/commit/9602e94910)).

* **Email codec:** Add initial email codec for encoding documents as email-compatible HTML with optimized images ([c3bb85c](https://github.com/stencila/stencila/commit/c3bb85cc19)).

* **Themes:** Add design tokens for heading numbering (`--heading-numbering`) and per-heading colors (`--heading-h{n}-color`) with support in both HTML and DOCX output. Add `--article-toc` token for document table-of-contents configuration ([d22e4c6](https://github.com/stencila/stencila/commit/d22e4c6631), [dd807582](https://github.com/stencila/stencila/commit/dd807582ee), [dcc9021](https://github.com/stencila/stencila/commit/dcc9021faa)).

* **CLI:** Add progress bars for site render and push operations, improving visibility into long-running tasks ([f06122e](https://github.com/stencila/stencila/commit/f06122eab9)).

* **CLI:** Add `config check` command for validating configuration files ([fc52d8c](https://github.com/stencila/stencila/commit/fc52d8cfd3)).


### Bug Fixes

* **LaTeX codec:** Improve handling of line comments, `\ContinuedFloat` command, and additional `\usepackage` cases. Extract article metadata when decoding and optimize island images for DOCX output ([30b0efcb](https://github.com/stencila/stencila/commit/30b0efcb47), [b314a0d](https://github.com/stencila/stencila/commit/b314a0db5f), [c0b92673](https://github.com/stencila/stencila/commit/c0b92673e3), [09f764d](https://github.com/stencila/stencila/commit/09f764d685)).

* **Config:** Enforce strict validation by denying unknown fields in configuration, with improved error messages when workspace ID is missing for features that require it ([15abb6946](https://github.com/stencila/stencila/commit/15abb6946f), [311f69d](https://github.com/stencila/stencila/commit/311f69d1ee)).

* **Web:** Improve mobile layout including article width, navigation menu behavior, font scaling, and sidebar toggles. Bundle icons for better offline support ([e7b3a26](https://github.com/stencila/stencila/commit/e3fbfb53e6), [3d6c80c](https://github.com/stencila/stencila/commit/3d6c80c0aa), [439f02a](https://github.com/stencila/stencila/commit/439f02a1c7)).

* **Themes:** Fix layouts for styled blocks and sections, consistently apply spacing to block margins, and cache resolved variables for improved performance ([1d6f45b](https://github.com/stencila/stencila/commit/1d6f45b8dc), [7c86a92](https://github.com/stencila/stencila/commit/7c86a92ae3), [dd153980](https://github.com/stencila/stencila/commit/dd15398088)).


### Performance Improvements

* **Sites:** Render documents in parallel, precompute navigation structures once per render, resolve logo once, and get repository info once for significant speed improvements on large sites ([e53be57](https://github.com/stencila/stencila/commit/e53be57a84), [e4386b3](https://github.com/stencila/stencila/commit/e4386b3ea3), [52355166](https://github.com/stencila/stencila/commit/52355166fa)).

* **Bibliography codec:** Lazily load citation locales once rather than on each citation ([670425d](https://github.com/stencila/stencila/commit/670425d169)).

* **Config:** Use global singleton config object to avoid repeated parsing ([46a1dc47](https://github.com/stencila/stencila/commit/46a1dc4738))



# [2.12.0](https://github.com/stencila/stencila/compare/v2.11.0...v2.12.0) (2025-12-23)


### Features

* **CLI:** Add `outputs` command with `add` and `remove` subcommands for managing output configurations, including spread and argument options similar to the `site` command ([00fbfb6](https://github.com/stencila/stencila/commit/00fbfb677f), [cb286ed](https://github.com/stencila/stencila/commit/cb286ed1d8), [321d6c3](https://github.com/stencila/stencila/commit/321d6c314a)).

* **CLI:** Add interactive `select` and `multiselect` prompts to the `ask` command for improved user input handling ([9f90e90](https://github.com/stencila/stencila/commit/9f90e90b88)).

* **Workspace:** Add `init.sh` script support for workspace initialization ([8ec20c4](https://github.com/stencila/stencila/commit/8ec20c4e2d)).


### Bug Fixes

* **Markdown codec:** Treat Mermaid code blocks as executable by default, enabling diagram rendering without explicit configuration ([3584a6c](https://github.com/stencila/stencila/commit/3584a6cb70)).

* **CLI:** Validate site route placeholders and harmonize site and outputs configuration and commands ([bf35705](https://github.com/stencila/stencila/commit/bf35705a1f), [b13e901](https://github.com/stencila/stencila/commit/b13e9015f0)).

* **CLI:** Refactor `init` command to initialize configuration files ([c01d195](https://github.com/stencila/stencila/commit/c01d195bc5)).

* **Cloud:** Use `STENCILA_WORKSPACE_ID` environment variable when available for workspace identification ([933b085](https://github.com/stencila/stencila/commit/933b085098)).

* **Workspace:** Check user name independently of email, install Chrome browser, and force color for tracing logs ([cb6ad6c](https://github.com/stencila/stencila/commit/cb6ad6c464), [cdad93e](https://github.com/stencila/stencila/commit/cdad93eb7f), [cb94c46](https://github.com/stencila/stencila/commit/cb94c46a4d)).

* **Convert:** Disable Chrome sandbox when running in containers for improved compatibility ([78c16c1](https://github.com/stencila/stencila/commit/78c16c1da4)).

* **Node media:** Skip media file collection for visualization images to avoid unnecessary processing ([cb94c46](https://github.com/stencila/stencila/commit/fcd68c19f2)).

* **Rust/Web:** Upgrade dependencies for security and compatibility improvements ([440d34d](https://github.com/stencila/stencila/commit/440d34d69e), [0315ba2](https://github.com/stencila/stencila/commit/0315ba2283))



# [2.11.0](https://github.com/stencila/stencila/compare/v2.10.0...v2.11.0) (2025-12-09)


### Features

* **Schema:** Add `CreativeWork.bibliography` property to support explicit bibliography sections in documents ([808354a](https://github.com/stencila/stencila/commit/808354a3c)).

* **LaTeX codec:** Handle `\bibliography{}` and `\printbibliography` commands for proper bibliography decoding ([1c37a1a](https://github.com/stencila/stencila/commit/1c37a1a7d), [3ee948f](https://github.com/stencila/stencila/commit/3ee948f5a)).

* **DOCX codec:** Encode references section when present in documents ([e148fd8](https://github.com/stencila/stencila/commit/e148fd8cf)).


### Bug Fixes

* **CLI:** Default to not caching documents when opening, improving behavior for frequently edited files ([8b6ea6d](https://github.com/stencila/stencila/commit/8b6ea6d64)).

* **CLI:** Use message macro for variable interpolation and consistent capitalization of watch status messages ([05882363](https://github.com/stencila/stencila/commit/05882363d), [ca6c80c](https://github.com/stencila/stencila/commit/ca6c80ca9)).

* **Pandoc codec:** Support round-trip conversion of links to file paths and properly decode hard/soft line breaks to new lines ([f15ba62](https://github.com/stencila/stencila/commit/f15ba62b0), [38ba6e7](https://github.com/stencila/stencila/commit/38ba6e707)).

* **DOCX codec:** Encode code blocks as images when using the repro flag for better reproducibility ([d90d7b8](https://github.com/stencila/stencila/commit/d90d7b85c)).

* **Google Docs codec:** Restore verbatim character style from monospace runs ([7249b87](https://github.com/stencila/stencila/commit/7249b87b0)).

* **Links codec:** Improve detection of URL links, more consistent with GFM behavior ([6503b4a](https://github.com/stencila/stencila/commit/6503b4af2)).

* **Workspace:** Return a `no_changes` status when appropriate ([8fb34a3](https://github.com/stencila/stencila/commit/8fb34a35d)).


### Performance Improvements

* **Web:** Use Prism.js for syntax highlighting in static mode and add optimized `<stencila-image-object>` component for static views ([03a48a4](https://github.com/stencila/stencila/commit/03a48a490), [4b70398](https://github.com/stencila/stencila/commit/4b7039883)).

* **Base theme:** Adjust code line height to 150% for improved readability ([9d7088c](https://github.com/stencila/stencila/commit/9d7088c12))



# [2.10.0](https://github.com/stencila/stencila/compare/v2.9.0...v2.10.0) (2025-11-30)

### Features

* **GitHub issues codec:** Add support for pulling DOCX attachments from GitHub issues and issue comments. This new `ghi` codec allows you to use GitHub issues as a collaborative document workflow - attach Word documents to issues and pull them directly into your Stencila documents using `--from ghi`.

* **Email attachments remote:** Add support for pulling DOCX attachments from Stencila Cloud email-to-PR feature. This enables workflows where collaborators email document updates which can then be pulled into your local files.

* **LaTeX codec:** Decode citations and citation groups in coarse mode, improving handling of `\citep{}`, `\citet{}`, `\citeauthor{}`, and `\citeyear{}` commands.

* **Schema:** Add `NarrativeYear` citation mode for citations that only show the year in narrative form (e.g., "As noted by Smith in 1992"), complementing existing `Narrative` and `NarrativeAuthor` modes.

* **Cloud:** Add support for obtaining GitHub tokens through Stencila Cloud, simplifying authentication for GitHub-based workflows.

### Bug Fixes

* **CLI:** Improve colorizing of URLs in `ask` command output and remove extra blank lines ([717fb77](https://github.com/stencila/stencila/commit/717fb7779)).

* **CLI:** Add emoji range detection for better terminal output handling ([8722149](https://github.com/stencila/stencila/commit/8722149cd)).

* **Config:** Use correct regex pattern for site watch ID validation ([32d9c6a](https://github.com/stencila/stencila/commit/32d9c6ae5)).

* **Workspace:** Use `--to` and `--from` arguments for push and pull commands for clearer intent ([322dd03](https://github.com/stencila/stencila/commit/322dd0359)).

* **Web:** Update codec handling for instruction blocks ([a36bc8c](https://github.com/stencila/stencila/commit/a36bc8c6e)).



# [2.9.0](https://github.com/stencila/stencila/compare/v2.8.0...v2.9.0) (2025-11-27)


### Bug Fixes

* **Cloud:** End `logs --follow` when logs are complete ([e1b36dd](https://github.com/stencila/stencila/commit/e1b36dd95f))
* **Codecs:** Be consistent with use of `#` for internal links ([849ddaf](https://github.com/stencila/stencila/commit/849ddaf516))
* **LaTeX codec:** Allow for `tbl-` and `fig-` style labels ([ba2d534](https://github.com/stencila/stencila/commit/ba2d53470f)), add more command to package registrations ([3e56074](https://github.com/stencila/stencila/commit/3e56074220))
* **Markdown codec:** Avoid unnecessary reformatting of frontmatter ([86b7627](https://github.com/stencila/stencila/commit/86b762767e)), render executable title and abstract ([dd3791f](https://github.com/stencila/stencila/commit/dd3791fbc7)), only encode autolink if target is HTTP ([1f336fc](https://github.com/stencila/stencila/commit/1f336fccd7)), improve indentation for for, if and style blocks ([a521f90](https://github.com/stencila/stencila/commit/a521f90f7))
* **Node execution:** Do not skip compile of existing content ([ece9bc6](https://github.com/stencila/stencila/commit/ece9bc68d3))
* **Text codec:** Add newlines after code chunks as for other blocks ([1f47120](https://github.com/stencila/stencila/commit/1f471203d3)), encode outputs for executable code expressions and chunks ([dd3791f](https://github.com/stencila/stencila/commit/9a1c80eba5))


### Features

* **CLI:** Add `site` command with subcommands for managing sites including branches, domains, access control, and passwords ([5249f0c](https://github.com/stencila/stencila/commit/5249f0ca9e))
* **CLI:** Add spread rendering and push modes ([5382110](https://github.com/stencila/stencila/commit/5382110f46)), infer spread mode from output path, route, or title templates ([583410](https://github.com/stencila/stencila/commit/583410585a))
* **CLI:** Expose island decoding options ([265d9c2](https://github.com/stencila/stencila/commit/265d9c227f))
* **CLI:** Add dry run option for pushing to remotes ([fedbefd](https://github.com/stencila/stencila/commit/fedbefdad4))
* **Config:** Move to `stencila.toml` for configuration ([2c10e5b](https://github.com/stencila/stencila/commit/2c10e5bfac)), generate JSON schema for config ([ccd318c](https://github.com/stencila/stencila/commit/ccd318cce7)), introduce managed config keys ([bf9f1d1](https://github.com/stencila/stencila/commit/bf9f1d1f7b))
* **DOM codec:** Do not encode unnecessary attributes for static views ([584bab8](https://github.com/stencila/stencila/commit/584bab80cf))
* **Node media:** Collect media within raw HTML blocks ([ceef9fc](https://github.com/stencila/stencila/commit/ceef9fcc84))


### Performance Improvements

* **Site codec:** Only upload files that have changed ([a8a40cd](https://github.com/stencila/stencila/commit/a8a40cd448)), upload compressed HTML ([76d1848](https://github.com/stencila/stencila/commit/76d1848469))



# [2.8.0](https://github.com/stencila/stencila/compare/v2.7.0...v2.8.0) (2025-11-10)


### Bug Fixes

* **Bibliography codec:** Upgrade `hayagriva` dependency ([481aa39](https://github.com/stencila/stencila/commit/481aa3964))
* **CLI:** Improve messages for watch/unwatch commands ([8a49446](https://github.com/stencila/stencila/commit/8a494c466))
* **CLI:** Improve message when multiple remotes ([d0da8f1](https://github.com/stencila/stencila/commit/d0da8f119))
* **CLI:** Print current pull request ([ab6504b](https://github.com/stencila/stencila/commit/ab6504bbc))
* **Cloud:** Avoid watch request serialization issues ([101364d](https://github.com/stencila/stencila/commit/101364d5c))
* **Documents:** Fix remote status determination ([3facc96](https://github.com/stencila/stencila/commit/3facc966a))
* **Graphviz kernel:** Upgrade `layout-rs` dependency ([16244376](https://github.com/stencila/stencila/commit/16244376d))
* **Jupyter notebook codec:** Fix handling of data URIs ([4ab56a8](https://github.com/stencila/stencila/commit/4ab56a82d))
* **Jupyter notebook codec:** Improved encoding of outputs and VSCode metadata ([6221c60](https://github.com/stencila/stencila/commit/6221c6084))
* **Markdown codec:** Decode instruction message properly ([388f432](https://github.com/stencila/stencila/commit/388f432b3))
* **Markdown codec:** Parse instruction message properly ([3ee5707](https://github.com/stencila/stencila/commit/3ee5707ad))
* **Node:** Upgrade napi dependency ([029abd6](https://github.com/stencila/stencila/commit/029abd616))
* **Push:** Improve error messages ([7a9f9b8](https://github.com/stencila/stencila/commit/7a9f9b8c2))
* **Rust:** Upgrade dependencies ([cd507d4](https://github.com/stencila/stencila/commit/cd507d497))
* **Schema:** Walk over instruction message ([16e3e57](https://github.com/stencila/stencila/commit/16e3e5754)), ensures that inline executables are compiled and executed
* **Status:** Only show local file status in legend if deleted ([13ed77f](https://github.com/stencila/stencila/commit/13ed77f5b))
* **Status:** Show watch status ([91f1c6f](https://github.com/stencila/stencila/commit/91f1c6f38))
* **Watches:** Ensure the path is on the main branch ([d3e7e71](https://github.com/stencila/stencila/commit/d3e7e7179))
* **Workspace:** Do not copy over default python env ([56d3717](https://github.com/stencila/stencila/commit/56d3717bf))
* **Workspace:** Improve branch checkout strategy ([a82fa52](https://github.com/stencila/stencila/commit/a82fa52ad))
* **Workspace:** Improve branch handling ([b3f4141](https://github.com/stencila/stencila/commit/b3f41419d))
* **Workspace:** Improve logging for notification callback ([88330a6](https://github.com/stencila/stencila/commit/88330a645))
* **Workspace:** Push to current branch ([86a3ff0](https://github.com/stencila/stencila/commit/86a3ff058))
* **Workspace:** Set upstream on push ([fc30235](https://github.com/stencila/stencila/commit/fc30235bd))
* **Workspace:** Trust mise configs ([01c89f9](https://github.com/stencila/stencila/commit/01c89f926))
* **Workspace:** Use `--no-merge` option to avoid branching ([f80e11c](https://github.com/stencila/stencila/commit/f80e11c4f))
* **Workspace:** Use env vars if possible ([2eaae1d](https://github.com/stencila/stencila/commit/2eaae1d3b))


### Features

* **CLI:** Add command for fetching logs ([5edb2ed](https://github.com/stencila/stencila/commit/5edb2ed5f))
* **CLI:** Allow pushing to all files with remotes ([b49b21c](https://github.com/stencila/stencila/commit/b49b21c61))
* **Documents:** Remove deleted watch ids ([e9ee940](https://github.com/stencila/stencila/commit/e9ee94077))
* **VSCode:** Add commands for pushing and pulling documents ([8261739](https://github.com/stencila/stencila/commit/82617394f))
* **VSCode:** Add commands for watching and un-watching documents ([8981acb](https://github.com/stencila/stencila/commit/8981acbb1))
* **VSCode:** Add document tree view ([750fc1c](https://github.com/stencila/stencila/commit/750fc1c33))
* **Workspace:** Send finished notification on exit ([3b55231](https://github.com/stencila/stencila/commit/3b5523111))


### Performance Improvements

* **Workspace:** Also copy over default uv.lock ([e0077a6](https://github.com/stencila/stencila/commit/e0077a6b5))
* **Workspace:** Do not install tools up front ([8d997e0](https://github.com/stencila/stencila/commit/8d997e003))
* **Workspace:** Improve cache layering in Dockerfile ([473b06e](https://github.com/stencila/stencila/commit/473b06e20))



# [1.16.0](https://github.com/stencila/stencila/compare/v1.15.0...v1.16.0) (2022-07-29)


### Bug Fixes

* **Codecs:** Only call `to_remote` if file already exists ([25644ca](https://github.com/stencila/stencila/commit/25644ca7be60ed2e2164c7b9a40d508e6050cb16))
* **Google Docs codec:** Enable decoding of `Parameter` nodes from RPNGs ([f590252](https://github.com/stencila/stencila/commit/f590252b5e9409a8c2ff013e20781988f8d9f3fb))
* **Google Docs codec:** Use remote JSON when necessary ([d6b3de0](https://github.com/stencila/stencila/commit/d6b3de091d51ec7a12613f19110cc8d840b4776d))
* **HTML codec:** Add `size` attribute for inputs ([d6e40f1](https://github.com/stencila/stencila/commit/d6e40f18d2136e6603bb7e8e05eeceae30211313))
* **Pandoc codec:** Enable support for `Table`s ([8fb6507](https://github.com/stencila/stencila/commit/8fb6507a9658ab0db1e2828a4e11ac5440eb478d))
* **Pandoc codec:** Make `tex` the default language for math ([f7f4b37](https://github.com/stencila/stencila/commit/f7f4b371530157f970f5649793f9b31a1caf2976))
* **PNG codec:** Increase viewport size ([920e0c8](https://github.com/stencila/stencila/commit/920e0c84666def16c10ec7a7f6154fe5d553464a))
* **PNG codec:** Remove unecessary brace escapes ([7425a25](https://github.com/stencila/stencila/commit/7425a25d1e41bba72859116e8c63f9dfb4be6e52))
* **R kernel:** Improve tests for whether an output should be returned ([86ee0e1](https://github.com/stencila/stencila/commit/86ee0e12eafa9fa6760bbc3d4adddb3d9a45eecd))


### Features

* **Codecs CLI:** Add RPNG related options to `convert` command ([636b019](https://github.com/stencila/stencila/commit/636b01946263da716afe22d09056a64846709ab3))
* **Codecs:** Add a `--lossy` option to disable use of RPNGs ([053cf0d](https://github.com/stencila/stencila/commit/053cf0dc26f7bddabefb56de82e9efd2c0ef55f4))
* **Google Docs codec:** Add support for `MathFragment` and `MathBlock` ([2d129c4](https://github.com/stencila/stencila/commit/2d129c47f01767526b27612850187ab937f7a649))
* **Google Docs codec:** Add support for decoding `CodeFragment` nodes ([c042c1d](https://github.com/stencila/stencila/commit/c042c1db5fd8f516e2e65d8a7f5f6394f5b9b7ef))
* **Markdown and HTML codecs:** Support LaTeX and AsciiMath `MathFragment`s and `MathBlock`s ([9c16019](https://github.com/stencila/stencila/commit/9c1601973c1af37f908a0023ceca45a3bd102a73))
* **Markdown codec:** Add support for math blocks ([ce132bc](https://github.com/stencila/stencila/commit/ce132bc59e19f2bf99811a3e3fdcf4f8332eb2ae))
* **Pandoc and Markdown codecs:** Add initial support for bi-di conversion of `Parameter` nodes ([12fa6c3](https://github.com/stencila/stencila/commit/12fa6c38060f90d413f2629f20b6ec9edc887e75))
* **RPNG theme:** Use different indicators for each node type and support `Parameter` ([2376df1](https://github.com/stencila/stencila/commit/2376df1f8831963b42f75962f1e4656ef8d3e392))
* **Schema:** Add `Strikeout` and `Underline` inline content types ([c6d7753](https://github.com/stencila/stencila/commit/c6d7753ba8dc7888f9cfed0397b5d3fc4c8885a3))


### Performance Improvements

* **RPNG codec:** Use `data:self` dataURI to avoid duplication of image data for `CodeChunk` outputs ([491808d](https://github.com/stencila/stencila/commit/491808d33035f7a7037826488dec6494edb91185))

# [1.15.0](https://github.com/stencila/stencila/compare/v1.14.0...v1.15.0) (2022-07-21)


### Bug Fixes

* **Cloud integration:** Use node keys, rather than ids ([78c9fab](https://github.com/stencila/stencila/commit/78c9fab4d058ca907887fcbaff1bdc605a00ea07))
* **Google Doc codec:** Decode `order` of `List`s ([5efcc01](https://github.com/stencila/stencila/commit/5efcc01d3704041375d914a854639345dca24794))
* **Google Doc codec:** Fix handling of nested lists ([af4ea1e](https://github.com/stencila/stencila/commit/af4ea1e542d1b7b00b96fe535949e9a8b2a336ef))
* **Google Doc codec:** Remove unessary underlining of  links ([2184cab](https://github.com/stencila/stencila/commit/2184cabfae1293eb599c945358c6ed68d8a49a86))
* **Google Drive provider:** Pull images from temporary URLs ([a3ee671](https://github.com/stencila/stencila/commit/a3ee671418e42cf233f5981e76d8a37428b7a53d))
* **Goolge Doc codec:** Fix handling of superscripts and subscripts, and adjacent strings ([15baf7f](https://github.com/stencila/stencila/commit/15baf7f42b5e096d9e46f009c0094d1ec392fe0d))
* **Markdown codec:** Ensure table cells have no newlines ([a5c88cd](https://github.com/stencila/stencila/commit/a5c88cda194bb628788cfbcd9409f4514ad15659))
* **Pandoc codec:** Add node id of `CodeChunk`s and `CodeExpression`s ([e55c05c](https://github.com/stencila/stencila/commit/e55c05c6d2f5d172711b7cf5da2379dadf324595))
* **Rust:** Update dependencies ([5f12aa5](https://github.com/stencila/stencila/commit/5f12aa55a7b371679299d10de4b05b0cecea8260))
* **Word codec:** Add fallback to decode `CodeChunk`s and `CodeExpression`` from RPNG files ([62d8dbe](https://github.com/stencila/stencila/commit/62d8dbe882a977ee7cf3b73f5661ff81895e1c13))


### Features

* **Auth:** Add `provider_token` function ([3a5d0a3](https://github.com/stencila/stencila/commit/3a5d0a3b1a0cdb84501328d4b6ed490b328401ef))
* **Cloud integration:** Add `auth providers` subcommand ([263a524](https://github.com/stencila/stencila/commit/263a5244d37621e949166d1ed6e4c4ffaf013743))
* **Cloud integration:** Add functions for posting and retrieving nodes ([4aab9e9](https://github.com/stencila/stencila/commit/4aab9e9dd1373c9adfe9da932eb89a37142177a6))
* **Cloud integration:** Cache provider tokens to avoid additional requests ([f993501](https://github.com/stencila/stencila/commit/f99350110608d986578a53374fe67b51e2683f30))
* **Google Doc codec:** Decoding of lists including nested lists ([cc0d89c](https://github.com/stencila/stencila/commit/cc0d89cdc85633aa5db5abd26a5198f0d122b2fa))
* **Google Doc codec:** Implement encoding to Google Doc compatible `docx` ([5a35a37](https://github.com/stencila/stencila/commit/5a35a37aa3c825962ccb1efff0e12d171609e065))
* **Google Docs codec:** Create a new Google Doc when encoding ([f151f27](https://github.com/stencila/stencila/commit/f151f27fdd8f3012ccac3a085a6dd6747965a3c5))
* **Google Docs:** Initial version of `GdocCodec` for decoding Google Docs to Stencila `Article`s ([01d22c7](https://github.com/stencila/stencila/commit/01d22c79b5b581b379ba0d7e9ea26fde66b9bd43))
* **Pandoc codec:** Add `rpng_link` encoding option ([ea0bbb2](https://github.com/stencila/stencila/commit/ea0bbb2744449b8dd3bdc50fae6ac1fd09856ab0))

# [1.14.0](https://github.com/stencila/stencila/compare/v1.13.2...v1.14.0) (2022-07-15)


### Bug Fixes

* **Archive utilities:** Ensure parent directories are present ([da3466b](https://github.com/stencila/stencila/commit/da3466b060c619147330ede4483d7636aeeb7d27))
* **Cron utilities:** Sleep for each iteration of loop to avoid excessive spin ([63f2647](https://github.com/stencila/stencila/commit/63f2647a6877110a8ce76c707711eced82b6ea43))
* **Images:** Do not pull and write base layers by default ([1bd4213](https://github.com/stencila/stencila/commit/1bd4213ab34817f2eb67af8837842e273724c63f))
* **R kernel:** Make `Cairo` package optional ([2a9dae2](https://github.com/stencila/stencila/commit/2a9dae2a0877486845fb44db0f30764a00a9bda1))
* **Tasks:** Default to run all tasks with watches or schedules; allow backgrounding ([7ee173e](https://github.com/stencila/stencila/commit/7ee173ea67b333e5a25a88d9148cc2df88de54c4))
* **Tasks:** Do not let version pass though in `poetry:ensure` task ([7558299](https://github.com/stencila/stencila/commit/7558299aaa16aba71fc2e687c24afaf953ee6147))
* **Tasks:** Improve display of task logs ([c5703ac](https://github.com/stencila/stencila/commit/c5703ac93b0c2871ca0d011cd4481a40e0f58add))
* **Tasks:** Run tasks in background as well as `server` ([85fc569](https://github.com/stencila/stencila/commit/85fc56995430e7fe27046c31ce8e9c15c431b07d))
* **Tasks:** Use full path to asdf ([45d42ff](https://github.com/stencila/stencila/commit/45d42ffd47d997f0dc83451f6166c5ec4b68e3dd))


### Features

* **CLI:** Add `run` command for running tasks, documents and/or server ([011414d](https://github.com/stencila/stencila/commit/011414d4088e5569ab0ccb97cfa11503629f2d6c))
* **CLI:** Fallback to running a task if subcommand is unrecognized ([934626e](https://github.com/stencila/stencila/commit/934626e7d33d9dc6b2b5725ff78b38f6c1d895c6))
* **Images CLI:** Allow more than one image to be removed at a time ([6668a71](https://github.com/stencila/stencila/commit/6668a713c151de1d15dc662af816cf8cca5f0069))
* **Images:** Add `images save` subcommand ([a044147](https://github.com/stencila/stencila/commit/a04414738079ead1110c519c27741487b51e1ed1))
* **Images:** Add `images snap` subcommand ([aff445f](https://github.com/stencila/stencila/commit/aff445f4dbcd6d23a388141fb6ed5877c84389a9))
* **Task binary:** Enable installation of `task` ([3b6fc1f](https://github.com/stencila/stencila/commit/3b6fc1f3c69a6ad3c0739993ca5778542deb076a))
* **Tasks CLI:** Add an `-all` flag for listing all tasks ([19e1d0f](https://github.com/stencila/stencila/commit/19e1d0f9f2a0dbea24cbadda99eac81f77575e9c))
* **Tasks CLI:** Allow for tasks to be hidden from lists ([7f19060](https://github.com/stencila/stencila/commit/7f19060871bae6ce6c871f0f918a86757130e91d))
* **Tasks CLI:** Allow taks to be filtered by tool and action ([50944bd](https://github.com/stencila/stencila/commit/50944bd2270772e00749cffead9efff648c3a7c9))
* **Tasks:** Add `clean` and `purge` tasks ([95f4ca5](https://github.com/stencila/stencila/commit/95f4ca5acd1158df9be30dd9c78dc179123aa838))
* **Tasks:** Add `detect` tasks ([69b3866](https://github.com/stencila/stencila/commit/69b3866c083c6735b6ee48e86153442081b4cf61))
* **Tasks:** Add `tasks run` and `tasks analyze` commands and integrate ([973ecee](https://github.com/stencila/stencila/commit/973ecee4d8bab8f4d52f318617a4c9fe40788966))
* **Tasks:** Add a `default` tasks during detection and fallback to it ([d9710f1](https://github.com/stencila/stencila/commit/d9710f1310b3cef01f0fede1605793f5034e88c2))
* **Tasks:** Add a `tasks init` subcommand and ensure a `Taskfile` is present for `detect` and `run` ([7538713](https://github.com/stencila/stencila/commit/7538713ea782af70635df1d46f2b9a4f30e13c32))
* **Tasks:** Add generation of docs and tasks ([9d9244d](https://github.com/stencila/stencila/commit/9d9244d10a019cc874710653a27985937cf9ad2c))
* **Tasks:** Add support for `Aptfile`s ([2a51604](https://github.com/stencila/stencila/commit/2a51604daee111c050ad1bc027222e5191a94bb4))
* **Tasks:** Add tasks for updating `.gitignore` ([e6f9ae2](https://github.com/stencila/stencila/commit/e6f9ae26a6d5755b16ea436da3093a9c42952bfa))
* **Tasks:** Allow for custom `detect` tasks and for `detect` to be called in `build` ([3df1d9c](https://github.com/stencila/stencila/commit/3df1d9cc287d4fb34dc89a8fe938e6281142f9e5))
* **Tasks:** First iteration of task schedules and file watches ([d62767e](https://github.com/stencila/stencila/commit/d62767e889797aa9652d5bd0965f3f418f944e94))
* **Tasks:** Improve UX for running tasks ([170500a](https://github.com/stencila/stencila/commit/170500a8652f879fda1c876084bf9ddc9d68a975))
* **Tasks:** Inital versions of `Taskfile`s for dependency installation ([200f6b4](https://github.com/stencila/stencila/commit/200f6b4055c20745fc67c411ee2f7c89f5d7e551))
* **Tasks:** Initial iteration of a `podman` related tasks for handling projects with Dockerfiles ([05a928f](https://github.com/stencila/stencila/commit/05a928f1f8c36f7ec0060c433f901e4b9f196eb1))
* **Tasks:** Initial support for `Taskfile`s ([0f4f14c](https://github.com/stencila/stencila/commit/0f4f14c247faf5d177b6502a4e72f5b9575203b5))
* **Tasks:** Initial versions of project and sources tasks ([6cdb58a](https://github.com/stencila/stencila/commit/6cdb58aed0cc794f3d64712c5e5c4d38494f515a))

## [1.13.2](https://github.com/stencila/stencila/compare/v1.13.1...v1.13.2) (2022-07-11)


### Bug Fixes

* **Python parser:** Upgrade `tree-sitter-python` crate ([a1ac6c0](https://github.com/stencila/stencila/commit/a1ac6c076b0c415aab1dffd48d57f4ddc370b98f))
* **R microkernel:** Avoid issue with creating `png` graph devices in forks ([267efaf](https://github.com/stencila/stencila/commit/267efaf3426693d11ea301fa6c0b488df60be7b6))
* **Rust:** Update dependencies ([f463faa](https://github.com/stencila/stencila/commit/f463faac57aeb8899af8838577450e3d53a8aacb))
* **Rust:** Upgrade `google-drive` crate ([fbf5a7f](https://github.com/stencila/stencila/commit/fbf5a7f2d74470209fb3af2bea90870f6b71ca7c))
* **Rust:** Upgrade `once_cell` and `regex` crates ([873ac56](https://github.com/stencila/stencila/commit/873ac5643b2ff37b9bd7b6521dfee323edbbdc49))
* **Rust:** Upgrade `path-slash` crate ([386387d](https://github.com/stencila/stencila/commit/386387d41e9731b0c1ecb0595452197c597df1d3))
* **Rust:** Upgrade transitive dependencies using `cargo update` ([b06db74](https://github.com/stencila/stencila/commit/b06db74018d761854ce21d6ef899675bec0df297))

## [1.13.1](https://github.com/stencila/stencila/compare/v1.13.0...v1.13.1) (2022-06-29)


### Bug Fixes

* **Rust:** Update dependencies ([187c3fe](https://github.com/stencila/stencila/commit/187c3feb65bbb291c0962c5c4c7d48a2c17a888a))

# [1.13.0](https://github.com/stencila/stencila/compare/v1.12.0...v1.13.0) (2022-06-23)


### Bug Fixes

* **Filesystem utils:** Use `create` and `truncate` options for usual behaviour ([abb38a4](https://github.com/stencila/stencila/commit/abb38a4438a47a5e79aa26fc6c2217a3714ee9e6))
* **Orgs:** Add fields available in `orgs show` command ([a0d91d9](https://github.com/stencila/stencila/commit/a0d91d9af6c1f6238f5a49dd381c61393e190aee))
* **Projects:** Don't delete if invalid input ([cfead07](https://github.com/stencila/stencila/commit/cfead07013ae95d94bf7432078d9d61f5363ec3b))


### Features

* **CLI utilities:** Use `cli-table` crate for displaying tables of structs ([6edf465](https://github.com/stencila/stencila/commit/6edf46509e46668927357d8a1c4ca9d22e78b3a6))
* **Cloud integration:** Add commands for managing API access tokens ([a648d12](https://github.com/stencila/stencila/commit/a648d120e0ef3623984c9308e0b762cbedd84e76))
* **Cloud integration:** Add project and project members commands ([15f1dd6](https://github.com/stencila/stencila/commit/15f1dd6378bd192497a1e121ebecbf233b5e2589))
* **Cloud projects:** Add `clone`, `pull`, and `push` actions for projects ([15c845d](https://github.com/stencila/stencila/commit/15c845d421bb27a7b79b128ae8048c7aa92f9891))
* **Cloud projects:** Add ability to create projects; improve other commands ([67c271f](https://github.com/stencila/stencila/commit/67c271f7c4691de134dd34334be21eecb612c2ee))
* **Filesystem utilities:** Add `open_file_600` function ([a81d8bb](https://github.com/stencila/stencila/commit/a81d8bbd1421c3ff3419649a331b6f52e0c0e33b))
* **Organizations:** Initial iteration of `orgs` command for CLI ([31f2556](https://github.com/stencila/stencila/commit/31f2556e178833bad64c97618658f1b641791f5f))
* **Orgs:** Add `orgs plan` command ([d88a9d6](https://github.com/stencila/stencila/commit/d88a9d6af4b68bf6fbcdaa6a9fc8f64ea477f4f2))
* **Orgs:** Add `orgs usage` command ([0d51cff](https://github.com/stencila/stencila/commit/0d51cffcde3a823ba0f84435c303c3434e322eea))
* **Orgs:** Add org activity logs ([2adb096](https://github.com/stencila/stencila/commit/2adb096061a1fbdd2157a3d5d3c1dcf3e681d2c8))
* **Orgs:** Allow setting of default org ([89d9711](https://github.com/stencila/stencila/commit/89d9711e96365b655b7232a675bbd8bcda66e2de))
* **Project members:** Improve table layout ([eeb0c0f](https://github.com/stencila/stencila/commit/eeb0c0fdebc94da9dd0dbd3d951dc56896c8eaac))
* **Projects:** Allow members to be added using their username ([d28afb6](https://github.com/stencila/stencila/commit/d28afb66a2492bda76b5f5f37501d014544b08b2))
* **Rust:** Add `cloud` crate ([8c8c414](https://github.com/stencila/stencila/commit/8c8c41421c2f11d937111d9337a463bef4673921))
* **Teams:** Add `teams` CLI subcommand ([040bab7](https://github.com/stencila/stencila/commit/040bab74d045bd960b7be567e8fa0af03e3f6077))
* **Users:** Add `users find` CLI command ([6e43872](https://github.com/stencila/stencila/commit/6e438725f8f73f6834a7b027e9741379f17a32b2))
* **Users:** Add `uses invite` CLI command ([0b2c301](https://github.com/stencila/stencila/commit/0b2c301372d06baa136bff65b8b9e48f7d1d1e7d))

# [1.12.0](https://github.com/stencila/stencila/compare/v1.11.0...v1.12.0) (2022-06-16)


### Features

* **Images:** Add `list`, `pull`, `push` and `remove` actions ([753d814](https://github.com/stencila/stencila/commit/753d814776aa891d4dd83ce7566d24b3e600f5dd))


### Reverts

* Revert "chore(Rust): Ignore `clap` deprecation warnings" ([d418755](https://github.com/stencila/stencila/commit/d41875570a33c818492e642012a87f6d83d550e7))

# [1.11.0](https://github.com/stencila/stencila/compare/v1.10.0...v1.11.0) (2022-06-13)


### Bug Fixes

* **Apt buildpack:** Do not add `.deb` suffx unecessarily ([7e6534f](https://github.com/stencila/stencila/commit/7e6534f290448d29fff7d7493a51a8abb4ef9c54))
* **Binary:** Improve parsing of sematic version strings ([fc7331c](https://github.com/stencila/stencila/commit/fc7331c5db56739d1436205a1c3a8441ca9a1c41))
* **Buildpack image:** Calculate a DiffID for layers ([e000d22](https://github.com/stencila/stencila/commit/e000d224132655256da267385dd42dbd230b4636))
* **Buildpacks:** Fallback to a temporary dir if necessary ([8a8e805](https://github.com/stencila/stencila/commit/8a8e805b5ff9574a9a4e09860b9abf2c1ca20425))
* **CLI utilities:** Upgrade `clap` crate & linting ([b33c9bc](https://github.com/stencila/stencila/commit/b33c9bc15de9b78419db079cddd39a094c02d5fe))
* **CLI utilities:** Upgrade `syntect` and `linya` ([129b5b8](https://github.com/stencila/stencila/commit/129b5b808b6d7c86bcbc246b6b820dd71d169310))
* **CLI:** Migrate from `structopt` to `clap` v3 ([e81e691](https://github.com/stencila/stencila/commit/e81e691177f13a79fea2bb8c887f382636edc79c))
* **CLI:** Upgrade various crates used in top level ([0aef3d2](https://github.com/stencila/stencila/commit/0aef3d21c272842cc46eaf063a81ce0078e7e5ed))
* **Dependencies:** Update `unicode-segmentation` ([45a5838](https://github.com/stencila/stencila/commit/45a58389792a85c729ae74a94efb1ed497c8207c))
* **Dependencies:** Upgrade `thiserror` ([7f87bf9](https://github.com/stencila/stencila/commit/7f87bf9c31570d4a82f3cfd1b306f1f9ef973ec5))
* **Google Drive provider:** Upgrade `google-drive` crate ([324b124](https://github.com/stencila/stencila/commit/324b1248a872392af4b1a81d932a5d26d4443ca8))
* **Graph:** Update `petgraph` ([3d75039](https://github.com/stencila/stencila/commit/3d75039c1df3a7192494cc57324d9a50f30d950f))
* **HTML codec:** Upgrade `quick-xml` crate ([075d272](https://github.com/stencila/stencila/commit/075d272cd0fc634d1395de5fcbe0ec15fa6bea15))
* **Image blob pulls:** Use `write_all` instead of `write`; use `async` IO where possible ([ea78cdf](https://github.com/stencila/stencila/commit/ea78cdff9a0cd9d995af3e507464f5e9459b872d))
* **Image distribution:** Fix buffering of blob uploads so chunk length is observed ([22aeda9](https://github.com/stencila/stencila/commit/22aeda979469aabd34e96e5824916c02c6dbfdd2))
* **Image distribution:** Use a `HEAD` request and avoid caching when checking for blob on registry ([429d111](https://github.com/stencila/stencila/commit/429d11130279965b2ea7f31c189b37121a7f0468))
* **Image distribution:** Use Docker media types for compatibility with registry ([0a4cff0](https://github.com/stencila/stencila/commit/0a4cff0e7fd28245ade69b77f46d0ce7d52df076))
* **Images:** Add DiffIDs and descriptors for image layers ([d292f84](https://github.com/stencila/stencila/commit/d292f8409bdb75e71c1c7803d81013aac30123c5))
* **Images:** Add support for symlinks in images ([3509ac6](https://github.com/stencila/stencila/commit/3509ac608b58321ebc92362dd0bfcb7e9578280a))
* **Images:** Add to `PATH` and `LD_LIBRARY_PATH` env vars for each layer ([d5eaa28](https://github.com/stencila/stencila/commit/d5eaa2887069ff4847bad289f376f6d715ad476b))
* **Images:** Allow for no changes in an image layer ([9481722](https://github.com/stencila/stencila/commit/948172274438bdfd066cbb137fa1e4fb6101732b))
* **Images:** Do not include `created` and `modified` times in snapshot entries ([0985b2a](https://github.com/stencila/stencila/commit/0985b2a185a5ebe76adc04189c55c1e6923de93e))
* **Images:** Ensure that paths are separated when prepended or appended ([a94b203](https://github.com/stencila/stencila/commit/a94b20380f87ea3f0eac065e95a870bb963ae59c))
* **Images:** Fix chunked blob pushes ([1ed4b08](https://github.com/stencila/stencila/commit/1ed4b083d0e034ec654f6e0626472487ada5be9e))
* **Images:** Fix compilation on non-`unix` operating systems ([af3d82c](https://github.com/stencila/stencila/commit/af3d82cdd3f1dcdc64bd566ebdf6d7bd299c7891))
* **Images:** Use `amd64` arch and update digests of image so they are echod to user on CLI ([e2b71be](https://github.com/stencila/stencila/commit/e2b71be157e2517b2c80a829d331a6bc1ce6bccc))
* **Images:** Use `tempfile` crate for better security and cleanup ([701f3de](https://github.com/stencila/stencila/commit/701f3decaba8a93fa02ceb949640cee981c4d53b))
* **Images:** Use `u32` literal to avoid compile error on windows ([3ee0bee](https://github.com/stencila/stencila/commit/3ee0beea9a279c4f8b04a1ee8e0b37f30b2cb959))
* **Images:** Verify manifest digest and use in annotations ([2cb3673](https://github.com/stencila/stencila/commit/2cb3673fbddb106b5dd066c10d098a9d68b00fcc))
* **Language buildpacks:** Link to the system-wide install if possible ([dc80521](https://github.com/stencila/stencila/commit/dc80521e6bdfb80b72d5925f951eec824aeb0ab3))
* **Microkernel:** Update `nix` ([21ac1f0](https://github.com/stencila/stencila/commit/21ac1f072beafe97f6cc07be36e4b1b80e849b64))
* **Node buildpack:** Calculate the version number for the current LTS version ([9d24133](https://github.com/stencila/stencila/commit/9d2413330b48ca19ed5f4cc017fd4d53de7d9ba0))
* **Pandoc codec:** Upgrade `pandoc_types` ([96f57de](https://github.com/stencila/stencila/commit/96f57de108e6910df858e46c856cfc37b4463042))
* **PNG codec:** Avoid screenshot with 0 height error ([f0f4b56](https://github.com/stencila/stencila/commit/f0f4b56deb596f6dae63d27893c72cf46ab29773))
* **Python binary:** Use `python3` as name (and `python` as alias) ([559dc90](https://github.com/stencila/stencila/commit/559dc905bce9fe0c64e934f288e7e5a9fecec089))
* **Python buildpack:** Use `python3` explicitly ([d4ff206](https://github.com/stencila/stencila/commit/d4ff206acbd4c2363c27122a70dfe93fa1fa65b8))
* **R buildpack:** Add missing `Renviron` file ([4e86ce4](https://github.com/stencila/stencila/commit/4e86ce4801b50258e617ead0234bf6224c3d25b9))
* **R buildpack:** Only build `RenvLayer` if R files present ([36dbf5b](https://github.com/stencila/stencila/commit/36dbf5b76e8353068a57d7f23550b195a3ec1bf6))
* **R buildpack:** Set `R_DOC_DIR` env var ([344b310](https://github.com/stencila/stencila/commit/344b31096d04d30750a9f5dee72c181a50cc13d5))
* **R Buildpack:** Update env vars, paths and metods for new version of `renv` ([b8ddc5b](https://github.com/stencila/stencila/commit/b8ddc5b3434cfd6846ae1588e834f34a732be55f))
* **Rust:** Update dependencies ([0cce85a](https://github.com/stencila/stencila/commit/0cce85a21a3c2b676fce092f9e050474656e56ba))
* **Server:** Update `axum` and `tower-http` crates ([8d10af5](https://github.com/stencila/stencila/commit/8d10af503a099ac63bfef2630a66c364eba494d0))
* **Stencila buildpack:** Do not create `launch.toml` if no build entry ([5f6e338](https://github.com/stencila/stencila/commit/5f6e338269fecb995221bb267e66f3e903923e0a))
* **Stencila buildpack:** For non-local builds install into the layer dir ([5728db4](https://github.com/stencila/stencila/commit/5728db4592e3f2a3195f335fdc85be247e98c037))
* **Stencila buildpack:** Update layer rather than always recreating ([0d817da](https://github.com/stencila/stencila/commit/0d817da9a86dca3a53e16a44730aec3c15ba516e))
* **UUIDs:** Upgrade `smartstring` crate ([7efb41a](https://github.com/stencila/stencila/commit/7efb41a497af5a844ff186da2a0b3b577f448b27))
* **Web clients:** Update dependencies ([800ae24](https://github.com/stencila/stencila/commit/800ae24e0913819e2d0b0c4ca0a8624e81be897e))


### Features

* **Binaries:** Add `--into` as an alias for `--dest` for `install` sub-command ([aa2f858](https://github.com/stencila/stencila/commit/aa2f858812ff7fe57f744b59095bf8d6de884581))
* **Buildpack images:** Compress layers ([1ab95ef](https://github.com/stencila/stencila/commit/1ab95ef366df1c9fe2dae7ffa3d3d4fa3f80e084))
* **Buildpack images:** Implement OCI image layout spec ([ee74cfa](https://github.com/stencila/stencila/commit/ee74cfa53f2e0058988fc406cee6b439b3a424c8))
* **Buildpack images:** Initial implementation of image distribution ([544eb20](https://github.com/stencila/stencila/commit/544eb2080f597f1087a460cf591b25dbf5916fbb))
* **Buildpack images:** Use `rkyv` for faster serialization and deserialization of snapshots ([d8d1605](https://github.com/stencila/stencila/commit/d8d1605bd5a5915ac5ac3bb1f2c39732e2caeb42))
* **Buildpack layers:** Add `layer` methods for creating OCI layer descriptors for snapshots ([9eeb337](https://github.com/stencila/stencila/commit/9eeb33742b7606d7e7daf3acbcd206f0575d4fa0))
* **Buildpacks:** Add `prebuild_all` function ([835eedc](https://github.com/stencila/stencila/commit/835eedc8d50a6c65058a028e0b4da51bc5d29e14))
* **Buildpacks:** Initial iteration of image layer creation from buildpacks ([9ca08b5](https://github.com/stencila/stencila/commit/9ca08b5ab37d1b17f1b95047bcc67cbc2462dd9b))
* **Chromium binary:** Install Chromium from `macchrome/linchrome` releases ([9646a52](https://github.com/stencila/stencila/commit/9646a52884c1af5a4cec98bf09220624281cf404))
* **CLI:** Integrate `images` subcommand ([eb31ccc](https://github.com/stencila/stencila/commit/eb31ccc440097984264b4aa6b863b1f59c7ae661))
* **Images CLI:** Initial implementation of `build` command ([a9747d3](https://github.com/stencila/stencila/commit/a9747d3a94c1357040b1a6088729afe5254e1f8a))
* **Images:** Add `--manifest-format` option ([1e5fa85](https://github.com/stencila/stencila/commit/1e5fa85c5ebfa457b8910568dede6c14d3fbded2))
* **Images:** Add `--no-workspace` and `--layout-complete` options ([7c72fd2](https://github.com/stencila/stencila/commit/7c72fd2baf9e6ac233d27eb9995b806f75cad634))
* **Images:** Add `-no-diff` option to allow complete replicas of layer directories ([c97393c](https://github.com/stencila/stencila/commit/c97393c6fbc5d686682a0e01cd40a24ca623d7dc))
* **Images:** Add `STENCILA_IMAGE_REF` env var and use as default for `--from` ([3c8330b](https://github.com/stencila/stencila/commit/3c8330b5ca999efd1c2227dce7b31feb3b7110b8))
* **Images:** Add annotations to layer descriptors ([45d7989](https://github.com/stencila/stencila/commit/45d7989cd2cbb9a2c70e986d343277f9ece159fe))
* **Images:** Add parsing of image specs ([31d2926](https://github.com/stencila/stencila/commit/31d29262e614cfab8bcd5b68da05514713c65c8f))
* **Images:** Allow for `.dockerignore` and `.containerignore` files in working dir ([a83d30c](https://github.com/stencila/stencila/commit/a83d30c37130e55014e038e1356f82def3c51c1f))
* **Images:** Build image from source using buildpacks ([b6b7dfb](https://github.com/stencila/stencila/commit/b6b7dfb460e361de99b87928629ab9d8f6d8e6fb))
* **Images:** Implement pulling of images from registry ([c0be491](https://github.com/stencila/stencila/commit/c0be491a77cb7e8489859026d820f3eb17c2262f))
* **Images:** Implements cross-repository mounting ([7cb32ea](https://github.com/stencila/stencila/commit/7cb32ea4ab481ee99a2e4ad4bc6066ec08730285))
* **Images:** List up to 100 additions, modifications and deletions in each layer's annotations ([2d63091](https://github.com/stencila/stencila/commit/2d630910c78f8a846845be45a0421f072becfb55))
* **Images:** Set images based on `.image-labels` file ([121757c](https://github.com/stencila/stencila/commit/121757c0d5b48ab9bb5bac07b9ed619d0142f315))
* **Images:** Set working dir and env variables in images ([28d25c8](https://github.com/stencila/stencila/commit/28d25c8671b27e576f426594248a09e4a14d6fbb))


### Performance Improvements

* **Images:** Allow for `application/vnd.oci.image.layer.v1.tar+zstd` layer media type ([0b95150](https://github.com/stencila/stencila/commit/0b951507b7625050c536db67743313b66b687917))
* **Images:** Do not recalculate digest on pull of layers ([0a5e0e8](https://github.com/stencila/stencila/commit/0a5e0e8d4ac76abb34bfc39354aa9fe27738d507))
* **Images:** Reduces compression level for much faster image writes ([bb1af3e](https://github.com/stencila/stencila/commit/bb1af3e65fc8d1c6f9a40564cc12b3ff3e27a82a))
* **Images:** Use a `BufWriter` when dowloading blobs and increase chunk size when uploading ([413d618](https://github.com/stencila/stencila/commit/413d618de2fa70e026bf84d39cb0c383571a6256))

# [1.10.0](https://github.com/stencila/stencila/compare/v1.9.2...v1.10.0) (2022-05-19)


### Bug Fixes

* **Apt buildpack:** Fix bug causing layer to be recreated ([760b90a](https://github.com/stencila/stencila/commit/760b90ae931ddbda6fb1985b46e484d5d340e439))
* **Apt buildpack:** Update rather than replace layer when list of packages changes ([f95381b](https://github.com/stencila/stencila/commit/f95381b428c90a2fe78cd2c4f64ff4537e3f677b))
* **CLI:** Improve subcommand titles ([0adc7d8](https://github.com/stencila/stencila/commit/0adc7d8d3f0e0684dc9c9f43969e9ae349a6edde))
* **Stencila buildpack:** Launch with `--url` suitable for use in container ([7f1a821](https://github.com/stencila/stencila/commit/7f1a8216316198d6b302b1bc0b0d9261641e2b45))


### Features

* **Apt buildpack:** Use repository mirrors with option to turn off ([98abff7](https://github.com/stencila/stencila/commit/98abff7f692e40d70445c25ec94ddf1661ef7ad2)), closes [#1434](https://github.com/stencila/stencila/issues/1434)

## [1.9.2](https://github.com/stencila/stencila/compare/v1.9.1...v1.9.2) (2022-05-16)


### Bug Fixes

* **PNG & PDF codecs:** Wait for Web Components to be hydrated before rendering ([d42c4f9](https://github.com/stencila/stencila/commit/d42c4f94781580d4b9656827832fbd013ffaf9f4))
* **PNG and PDF codecs:** Load themes from local files and do not load component JS ([5c415c4](https://github.com/stencila/stencila/commit/5c415c47219690f6c536d8d27f631fe66a7970b6))
* **RPNG codec:** Improve styling, resolution and aspect ratio of RPNGs ([ef12e92](https://github.com/stencila/stencila/commit/ef12e9250e6c7aeabdcdd9cf96bf4afb4a5e214b))
* **RPNG theme:** Improve appearance in absence of components ([ccd8181](https://github.com/stencila/stencila/commit/ccd8181f7650a5833760a0772546fea2fb6685b0))

## [1.9.1](https://github.com/stencila/stencila/compare/v1.9.0...v1.9.1) (2022-05-15)


### Bug Fixes

* **Web terminal:** Handle error cases in `select!` to avoid infinite loops on disconnections ([c36c539](https://github.com/stencila/stencila/commit/c36c539895f7ee7e9d31aab0ab42e4796941e9c4))

# [1.9.0](https://github.com/stencila/stencila/compare/v1.8.0...v1.9.0) (2022-05-14)


### Bug Fixes

* **Cargo.toml:** Correct ordering of YAML tables ([1996878](https://github.com/stencila/stencila/commit/19968783fb5b14d316b1b933853bb96eb7c7be8b))
* **Server:** Drop read lock on WebSocket clients within ping task; improve logging ([2bc3e53](https://github.com/stencila/stencila/commit/2bc3e53cb794391ac80c2b713c671fa9d1a0bb9f))
* **Server:** Ping WebSocket clients periodically to keep connections alive; use alternative pty crate ([c2f3721](https://github.com/stencila/stencila/commit/c2f37214adc0bf41ba42f85eb4e589f54ffa1b21))
* **Web teminal:** Only use `pty-process` on Linux ([4c73ca6](https://github.com/stencila/stencila/commit/4c73ca6d1f4170a969a9203dc69626c788b797fb))
* **Web terminal:** Improve clean up after diconnects ([8baaf70](https://github.com/stencila/stencila/commit/8baaf7022a2d32bec13886a561542ba1d1e85060))
* **Web terminal:** Improve layout in browser ([17f4e93](https://github.com/stencila/stencila/commit/17f4e93fe22d56eb710c8976e5906d9c46dc8742))


### Features

* **Web terminal:** Use username (and in the future project) from JWT in Bash prompt; simplify server to single project use ([14bc6f2](https://github.com/stencila/stencila/commit/14bc6f2f144fc13dc05eba25d3bb71d76bf34f4d))

# [1.8.0](https://github.com/stencila/stencila/compare/v1.7.0...v1.8.0) (2022-05-12)


### Bug Fixes

* **GDrive provider:** Parse `open?id=` style URLs ([d492ec4](https://github.com/stencila/stencila/commit/d492ec4d48816b71ef2bf5e9d55309a905815680))
* **Key utilities:** Generate key with `sik` identifying prefix ([4a3b247](https://github.com/stencila/stencila/commit/4a3b24785df98b1679b9d40cf32e0b27ba793676))
* **Server:** Allow routing to more than one WebSocket path; remove need for `projectId` when conecting ([6424fbc](https://github.com/stencila/stencila/commit/6424fbc1201a5ec777808759597c5302594c61e0))
* **Server:** Do not warn if `STENCILA_SERVER_KEY` env var is set ([1e3a9b2](https://github.com/stencila/stencila/commit/1e3a9b286b8ca743dcf24052b76231d9697d5670)), closes [#1439](https://github.com/stencila/stencila/issues/1439)
* **Server:** Set `SameSite` value for token cookie properly ([d938617](https://github.com/stencila/stencila/commit/d93861793b02fd1089a2e6331ee94555f40d447a)), closes [#1438](https://github.com/stencila/stencila/issues/1438)


### Features

* **Server terminal:** Add terminal for attaching to remote instances ([1de900e](https://github.com/stencila/stencila/commit/1de900ee07e2d9774e7b9275d1521613b0f1e242))
* **Server:** Add `--log-requests` option ([2a51c3a](https://github.com/stencila/stencila/commit/2a51c3aa388edfafdbb0e9ba16dc77a68fcfe548))

# [1.7.0](https://github.com/stencila/stencila/compare/v1.6.1...v1.7.0) (2022-04-22)


### Bug Fixes

* **Server:** Update paths to web client JS and CSS ([9e64615](https://github.com/stencila/stencila/commit/9e64615b895e68e3ad88b3ffc391ddc5473b189f))
* **Web:** Set correct build target for browser packages ([8bf32c7](https://github.com/stencila/stencila/commit/8bf32c7a47cc9e7a279f816553318bc3e4c9aec8))


### Features

* **Server:** Add Prometheus metrics and `--max-inactivity` and `--max-duration` options ([c4e129c](https://github.com/stencila/stencila/commit/c4e129c5ac2842dc7430a500a0aa4b247dd2cdfb))

## [1.6.1](https://github.com/stencila/stencila/compare/v1.6.0...v1.6.1) (2022-04-21)


### Bug Fixes

* **Client:** Allow passing through Web Client options ([8b47e97](https://github.com/stencila/stencila/commit/8b47e97b8d84808500e5231f6e2ed7598cbee00e))
* **Sources:** Check for invalid destination path when creating a new `Source` ([f023a52](https://github.com/stencila/stencila/commit/f023a52032417cb4184c3434c7817f7724b9df5f))

# [1.6.0](https://github.com/stencila/stencila/compare/v1.5.1...v1.6.0) (2022-04-20)


### Bug Fixes

* **Google Drive provider:** Import Google Docs as `.gdoc` JSON ([c3f3d6a](https://github.com/stencila/stencila/commit/c3f3d6a87b7f9d76d125beaa17b9479db8c69626))
* **RPNG:** Use `compact` option, rather than deprecated "compact" theme ([6a9eeac](https://github.com/stencila/stencila/commit/6a9eeacc41c40027f75cb9c4dd9fb9da50affb6c))


### Features

* **Codecs:** Make all `EncodeOptions` available to `convert` CLI command ([6fbfd81](https://github.com/stencila/stencila/commit/6fbfd81f4cdf898f7f6350f939bcabff340b0bfa))

## [1.5.1](https://github.com/stencila/stencila/compare/v1.5.0...v1.5.1) (2022-04-19)


### Bug Fixes

* **Docker:** Install `openssl` and `ca-certificates` into `stencila/stencila:focal` ([6ee52ed](https://github.com/stencila/stencila/commit/6ee52edae1a26427f0c554815c66792e94bf3c16))
* **Files:** Do not panic if unable to make path relative ([1c14ab5](https://github.com/stencila/stencila/commit/1c14ab5e7248d7a65bff14a10f9f214b4048eb74))

# [1.5.0](https://github.com/stencila/stencila/compare/v1.4.1...v1.5.0) (2022-04-18)


### Bug Fixes

* **Binary:** Attempt to parse stderr lines a JSON log entries and use `level` and `message` properties ([9d88394](https://github.com/stencila/stencila/commit/9d883943e297c4d8c1c6c62bf7ac6644afcc1a5e))
* **Buildpacks:** Use correct builder image tag ([299e2b1](https://github.com/stencila/stencila/commit/299e2b19f2e8fa249c5b10501291832cbcb780e0))
* **CNB Builder:** Add `stencila_sources` buildpack ([c5f39b3](https://github.com/stencila/stencila/commit/c5f39b33c8ce05e83d1bcae5f1daaec825ded7ac))
* **Dependencies:** Upgrade to libcnb 0.7.0 ([e3f5cfd](https://github.com/stencila/stencila/commit/e3f5cfd606e983f2d784e124d6ccd53b0f539aae))
* **R buildpack:** Use `renv::snapshot` as default method for installing packages ([78502dd](https://github.com/stencila/stencila/commit/78502dd954d10bd62846d3bfd697752fee88deb7))
* **R buildpack:** Use R directly in `RenvLayer` ([bcc59d5](https://github.com/stencila/stencila/commit/bcc59d54cfe9148c91109fb81307019e8c9eb7e6))


### Features

* **Sources buildpack:** Add buildpack to import project sources during `detect` phase` ([f162b71](https://github.com/stencila/stencila/commit/f162b71458606f267856f99ceb4ccfcfc0258279))

## [1.4.1](https://github.com/stencila/stencila/compare/v1.4.0...v1.4.1) (2022-04-14)


### Bug Fixes

* **GitHub provider:** Improve message for 404 errors ([762b01a](https://github.com/stencila/stencila/commit/762b01a5b304804f5a3ce5e0db987cc6b7b0637d))
* **Google Drive provider:** Download non-Workspace files and improve error message on 404 ([276a291](https://github.com/stencila/stencila/commit/276a291d4bd85e192e9d03006d2c436ad6781d69))

# [1.4.0](https://github.com/stencila/stencila/compare/v1.3.0...v1.4.0) (2022-04-13)


### Bug Fixes

* **Error reporting and logging:** Make JSON format for errors and logs consistent ([196b7b5](https://github.com/stencila/stencila/commit/196b7b5610a5e3507135ad779c5c5419ea2745dd)), closes [#1430](https://github.com/stencila/stencila/issues/1430)
* **Formats:** Use `lowercase` serialization consistent with other enums ([7055a6a](https://github.com/stencila/stencila/commit/7055a6a9df992135869a9117257cd79ecf3911f4))
* **GitHub and Gitlab providers:** Allow for capitals in org and repo names ([e2cb873](https://github.com/stencila/stencila/commit/e2cb87357092ea6584d8e213c895c526f841ea8a))


### Features

* **Sources:** When importing a source enumerate the files imported ([07932ce](https://github.com/stencila/stencila/commit/07932ceaaf85fdf0956c2df01845e4e680246ecd))
* **Sources:** When using `--dry-run` option import files into a temporary folder ([f3c2067](https://github.com/stencila/stencila/commit/f3c20678a4978e285772c7d15f5a14aac177975d))

# [1.3.0](https://github.com/stencila/stencila/compare/v1.2.0...v1.3.0) (2022-04-07)


### Bug Fixes

* **Cron utilities:** Allow for "every DOW" and "on DOWs" phrases ([3444e9f](https://github.com/stencila/stencila/commit/3444e9ffd16614a9173e9e3595fcb96a38709000))
* **Cron utils:** Handle time zones and cron expressions properly ([931859f](https://github.com/stencila/stencila/commit/931859f0094fe41b71b6f12c5eae21df989b6525))
* **GitHub provider:** Fixes for changes in `octorust` API ([39bf2fc](https://github.com/stencila/stencila/commit/39bf2fc17305438887a76847dd768c11d06faaf9))
* **TypeScript parser:** Update `tree-sitter-typescript` and test fixture ([017a7c8](https://github.com/stencila/stencila/commit/017a7c86be068b1f15e9fa749d2d3fab866136d3))


### Features

* **Source cron schedules:** Allow for more than one expression ([64a5ff4](https://github.com/stencila/stencila/commit/64a5ff428067a1e38b56e7e41cc777877b808b79))
* **Sources:** Expose the provider that resolved the source ([264d5ee](https://github.com/stencila/stencila/commit/264d5ee442cb148f18b601a83de66c15cbffdebd))
* **Sources:** Include parsed node and cron schedule in source struct ([e92a9d8](https://github.com/stencila/stencila/commit/e92a9d82477b9e93c6635ef1ebfdcf2a5a39fa5e))

# [1.2.0](https://github.com/stencila/stencila/compare/v1.1.0...v1.2.0) (2022-04-07)


### Bug Fixes

* **Apt buildpack:** Fail detect if no `Aptfile` ([b0d10d0](https://github.com/stencila/stencila/commit/b0d10d029a9aaf44b6d215cf644a79624890f21f))
* **APT buildpack:** Include `lib` dir in library paths ([ffc6396](https://github.com/stencila/stencila/commit/ffc63969d6d5390297a71c93869b230822f155d7))
* **APT buildpack:** Various fixes including recreating layer on changes ([a2cb402](https://github.com/stencila/stencila/commit/a2cb40297e65a5a89e100ee4bf82cc5a2462c2ff))
* **ASDF binary:** Use new method ([451e055](https://github.com/stencila/stencila/commit/451e055c3ba15f8de6700fff133c5f72b199a73c))
* **Binaries:** Alway add operator (e.g. =) to semver requirements; add helper methods to `BinaryInstallation` ([f49a9e7](https://github.com/stencila/stencila/commit/f49a9e72a51095a322e8d583468ec6db661c3f5c))
* **Binaries:** Use static, cached versions list rather than rely on fetching them ([599f18e](https://github.com/stencila/stencila/commit/599f18e045adca529f47ea34bbb6ed474545738f))
* **Binary:** Apply and restore env vars before/after running ([4ce3756](https://github.com/stencila/stencila/commit/4ce37560f3ce733eb43aee7b78f26b6ae8fea6d1))
* **Binary:** Don't cache PATH ([3fe0ea0](https://github.com/stencila/stencila/commit/3fe0ea0ff24d277a265d9f25eda36f6a82b6f7c0))
* **Binary:** Improve log messages when uninstalling ([377ff11](https://github.com/stencila/stencila/commit/377ff119f669549b438406501952271c1e0bf101))
* **Binary:** Redirect to loggin by default ([d866a62](https://github.com/stencila/stencila/commit/d866a6240bf185219c61b9ee7334315e75413d82))
* **Buildpacks CLI:** Add option to show plans for all buildpacks ([71f110e](https://github.com/stencila/stencila/commit/71f110ef2b5f14bd4ee4d278b8a375c8cfbc7375))
* **Buildpacks:** Add tracing subscriber for displaying logs ([90d3d94](https://github.com/stencila/stencila/commit/90d3d9417b169b1c9ef501fb73553663edf0d3c4))
* **Buildpacks:** Check for changes in language versions in `existing_layer_strategy` ([1d4a438](https://github.com/stencila/stencila/commit/1d4a438cd9177733f0abf87319cc2f99319dc2a6))
* **Buildpacks:** make all buildpacks optional in builder ([c638a62](https://github.com/stencila/stencila/commit/c638a6283f4d85169fda35823404c54e9b7a43c2))
* **Buildpacks:** Output build plan before build ([2004184](https://github.com/stencila/stencila/commit/2004184dc90d731ce8a54b5cf2433ee8e8bfe4b3))
* **Codec:** Always ensure parent directory is created ([9c41d80](https://github.com/stencila/stencila/commit/9c41d80c5bc3597f87f954d07c1d4a8031aa661c))
* **Cron utilities:** Add AM/PM parsing for times ([f89a02d](https://github.com/stencila/stencila/commit/f89a02d73f82c904648bef4f5f31548cfea889ee))
* **Cron utilities:** Do less zeroing of hours & minutes ([59a7526](https://github.com/stencila/stencila/commit/59a7526b834047cc9d841ddf1d618df39f2be9bf))
* **Cron utilities:** Set seconds, minutes and hours to zero as necessary ([32c99fa](https://github.com/stencila/stencila/commit/32c99fad45c2272b893667ee8bc969dcd2d5d229))
* **Cron utilities:** Support lowercase city names for timezones ([1a3bda1](https://github.com/stencila/stencila/commit/1a3bda1b9d544139adddf27a2c45a5d3a0652717))
* **Cron utilities:** Zero seconds, minutes, etc when higher periods are not every ([b9c4c9c](https://github.com/stencila/stencila/commit/b9c4c9ce60f4251b961dbb8c905d01c33c3f9c8f))
* **dependencies:** update dependency smallest to v1.0.1 ([aeff7f1](https://github.com/stencila/stencila/commit/aeff7f107b925163cbe2acf9e56b0900d1d4401f))
* **dependencies:** update dependency wr to v0.2.1 ([aa27a20](https://github.com/stencila/stencila/commit/aa27a200bcfd6d9166e2857c6781d9411b73ccbf))
* **dependencies:** update docusaurus monorepo to v2.0.0-beta.17 ([81f4deb](https://github.com/stencila/stencila/commit/81f4debdc169df5ef0afb64596e77c5f9c0e71f2))
* **dependencies:** update rust crate color-eyre to 0.6.1 ([05d4922](https://github.com/stencila/stencila/commit/05d49223a55ebf8a6c5e5b5462319fa92f7e30c8))
* **Docker:** Use tag, branch or commit id for `STENCILA_VERSION` ([abb3f43](https://github.com/stencila/stencila/commit/abb3f433762999bd1ad316fb74d2cbcd4d8d1edd))
* **Documents:** Change to codec `from_path`/`to_path` args ([0eea5f5](https://github.com/stencila/stencila/commit/0eea5f5b94e735dc395886e0e1b13466417a30d3))
* **Filesystem utils:** Ignore "the source path is neither a regular file nor a symlink to a regular file" errors in `copy_dir_all` ([fd3ba35](https://github.com/stencila/stencila/commit/fd3ba358371ed235646a672c930e83f7901a31f2))
* **GitHub and Gitlab providers:** Detect more than one identier in a string ([6da08dc](https://github.com/stencila/stencila/commit/6da08dc34137b074f9cdce9f145aaedb9b241fd1))
* **GitHub provider:** Fix import of archives ([29a9ec5](https://github.com/stencila/stencila/commit/29a9ec548ecb03c75ebb13a9c3261fce32bb211d))
* **GitHub provider:** Handle paths properly ([3f7b589](https://github.com/stencila/stencila/commit/3f7b589fbbaf5ba04aeaa4960eaa1c3fcd8b4647))
* **GitHub provider:** Properly deal with desinations that are files ([ad07614](https://github.com/stencila/stencila/commit/ad0761492d6e47aed00e8d3a338d3a728efd1b76))
* **Help:** Remove deprecated config setting ([025e954](https://github.com/stencila/stencila/commit/025e95463ad43cce7eb8929216588863ff448c84))
* **HitHub provider:** Update dependencies ([4833a36](https://github.com/stencila/stencila/commit/4833a36d0646df89cbe07027a49004433057be2a))
* **HTTP provider:** Action defaults to "import" if empty ([1d6946e](https://github.com/stencila/stencila/commit/1d6946e5949c8368131e6d0b2300eceada2209dc))
* **HTTP provider:** Download to slugified file is destination is a folder ([c503cb5](https://github.com/stencila/stencila/commit/c503cb5b9edca713e839b47373d75bc417a0a341))
* **HTTP utilities:** Ensure that the parent directory of download destination exists; allow for extension with download to temp ([426435c](https://github.com/stencila/stencila/commit/426435c1909c9f1a7b3055343be476ccd3bc7b5d))
* **Microkernels:** Update call for new API ([baefa58](https://github.com/stencila/stencila/commit/baefa585e65040bce4a412e72691be29bc28ad15))
* **Node and Python buildpacks:** Do not version or cache main layer; fallback to highest installed version (if any) ([a071620](https://github.com/stencila/stencila/commit/a071620b47297a0abea4e51790950971b0a90c16))
* **Node bindings:** Update to new API for project source ([cd032d0](https://github.com/stencila/stencila/commit/cd032d0f2240d5540d2f7fcf037c5788174a889e))
* **Node buildpack:** Ensure layers are handled in correct order ([1b7195e](https://github.com/stencila/stencila/commit/1b7195eb5d555950163d839b6213d230543ce8cc))
* **Node buildpack:** Fix how `node_modules` are updated ([8780ba2](https://github.com/stencila/stencila/commit/8780ba2c80c76bc3b0b2fa93a83b3735e73c68e7))
* **Node buildpack:** Fix install of packages when using  Pack ([cc2b924](https://github.com/stencila/stencila/commit/cc2b924975b2adf8628cc84f1903d10d242a5f1d))
* **Node buildpack:** Several major improvements for compatability with CNB Pack ([5a2c1f3](https://github.com/stencila/stencila/commit/5a2c1f34a91bfccb1fa6c3167260835d35eaa977))
* **Node buildpack:** use installed version; add logging ([b553fec](https://github.com/stencila/stencila/commit/b553fece35ca6938a77a3ca095d4c4f5c10cfba7))
* **Pandoc:** Add mapping from 2.18.0 to 2.18 ([1fb9107](https://github.com/stencila/stencila/commit/1fb910791ed47913cecc335275d231848974d7b2))
* **Podman binary:** Include version in downloaded file names ([c2cf02e](https://github.com/stencila/stencila/commit/c2cf02eaa48304910f7566c7f8c12663afa247bd))
* **Poetry binary:** Requires at least Python 3.7 ([85d964b](https://github.com/stencila/stencila/commit/85d964b08e71126584c8eab19b49adf51f0520ab))
* **Providers:** Assign ids to all webhooks and use for path; add `hostname` function ([5ab1a85](https://github.com/stencila/stencila/commit/5ab1a85bae8a3e0fac357d38a7f4fa2418762e64))
* **Python buildpack:** Add symlink to `python` in layer `bin` ([b922267](https://github.com/stencila/stencila/commit/b922267d44db904cca136d780576a09ca8a4e081))
* **Python buildpack:** Install a `.venv` if needed; add logs ([cce5c23](https://github.com/stencila/stencila/commit/cce5c232a1b9881d4e9c7b17ebbba67d034c7ecb))
* **Python buildpack:** Install into a `.venv` in the working directory ([1a1f37a](https://github.com/stencila/stencila/commit/1a1f37a629f45087ef5f9d569bf22ec4b803d5bf))
* **Python buildpack:** Install Python from `apt` packages for CNB builds ([e573536](https://github.com/stencila/stencila/commit/e57353629895d7861024936842960499c6e43312))
* **Python:** Major refactoring and fixes for CNB and local builds ([1e56ef7](https://github.com/stencila/stencila/commit/1e56ef7fd89d7249bab4bd50c0ff459ee70539fb))
* **R binary:** Use remote list of versions rather than `asdf` ([861e448](https://github.com/stencila/stencila/commit/861e448fb726bd0ef571c6331be21d3b91971934))
* **R buildpack:** Allow `e` argument to `Rscript` ([2c883d3](https://github.com/stencila/stencila/commit/2c883d3258c1fa619b29248b8d5c38ca58f6e822))
* **R buildpack:** Fix missing `mut` when compiling on Windows ([b03ee57](https://github.com/stencila/stencila/commit/b03ee57876a9cd46a0e48f380512edb7c5e18995))
* **R buildpack:** More patching to make R and Rscript work ([9e75304](https://github.com/stencila/stencila/commit/9e75304bff99e489c94628ee1d82814b3a12793a))
* **R buildpack:** Various fixes and imporvements for package installs ([0f6bf4c](https://github.com/stencila/stencila/commit/0f6bf4cccb8628fd64a6fbedab8eddcf1968a352))
* **R parser:** Use `tree-sitter-r` v0.19.5 ([0589b40](https://github.com/stencila/stencila/commit/0589b40bbad69bc3d617d6abad87c55a0e4735ad))
* **Sources:** Use `DeriveDisplayOrder` for all subcommands ([964b3eb](https://github.com/stencila/stencila/commit/964b3eb603858f5ccd4d694cc6a65280bee80786))
* **Sources:** Use options for import ([6bfceee](https://github.com/stencila/stencila/commit/6bfceeeb908328b66ccef78fd7c05f6c02d72855))


### Features

* **Apt buildpack:** Initial iteration of a buildpack for installing `apt` packages ([d3a470c](https://github.com/stencila/stencila/commit/d3a470ce7456e644448ae238e1b666bab0acff4b))
* **Asdf binary:** Add `binary-asdf`crate and using to install R and Python on Linux and Mac ([bad3a3f](https://github.com/stencila/stencila/commit/bad3a3f864d4ccc8151b9da4ce3fb14fdbae9d97))
* **Binaries:** Add `binary-pack` and `mini_main` ([1760137](https://github.com/stencila/stencila/commit/1760137c4b1b2d7abe8ddf5b09394fd7875fa039))
* **Binaries:** Add `require_sync` function ([674ae0a](https://github.com/stencila/stencila/commit/674ae0a485ecf1eda4b1f0df110b84c882f82ef4))
* **Binaries:** Dynamically generate list of installable versions ([78b1eea](https://github.com/stencila/stencila/commit/78b1eea3c23d0d54fec305e218ef9d5b17e428c3))
* **Binary:** Add `installed_at` method ([41c5aee](https://github.com/stencila/stencila/commit/41c5aee94cb2862b61f699441c747c31f10b4ddb))
* **Buildpack:** Add `is_local_build` and `is_cnb_build` functions ([e4b4751](https://github.com/stencila/stencila/commit/e4b4751cc68bcca4d74078f4c99fc3037924933a))
* **Buildpack:** Add common layer metadata types ([906aac3](https://github.com/stencila/stencila/commit/906aac34fb45e2ebf6fd0b1016d6a9b605386eeb))
* **Buildpacks:** Add `detect_all` and `build_all` functions; use in CLI ([a524797](https://github.com/stencila/stencila/commit/a5247975a51b76e438c7b0159c0d6e0cbfb4e544))
* **Buildpacks:** Add a `plan` command to preview the build ([c081366](https://github.com/stencila/stencila/commit/c081366da11d2da10b953dadcf6461432b1c48f5))
* **Buildpacks:** Add buildpack related crates ([cd845f4](https://github.com/stencila/stencila/commit/cd845f4de9eade7f60dc42ca85c4337e07fd06ba))
* **Buildpacks:** Add initial iteration of `detect` logic for Node.js, Python and R buildpacks ([89838de](https://github.com/stencila/stencila/commit/89838def6d54808961dd704a2609b617edcfa6bc))
* **Buildpacks:** Add option for simulating build on a CNB platform; refactor `clean` command` ([c7307a7](https://github.com/stencila/stencila/commit/c7307a743296be841a14df0b600da6fa2c1e1594))
* **Buildpacks:** Initial iteration of the `pack` method and CLI command ([83bb27f](https://github.com/stencila/stencila/commit/83bb27f2cc9f25b9006102a29478f6c8b188e7aa))
* **CLI utilities:** Add `mini_main` macro for easy, per-crate, test CLIs ([b558b31](https://github.com/stencila/stencila/commit/b558b31058e647762a7645fef74a7eba3c2a0be8))
* **CLI utils:** Add functions for easily assessing if output steams are TTY ([cfc4b65](https://github.com/stencila/stencila/commit/cfc4b65b530accda8069a7f017bc47485e8a50ab))
* **CLI:** Add `--json`, `--yaml` and `--md` global options ([a140167](https://github.com/stencila/stencila/commit/a1401674b1ce70c1c0abd348cdc856694ae5da16))
* **CLI:** Add `providers` command to CLI ([6e2b517](https://github.com/stencila/stencila/commit/6e2b517dd81d0a860f1bda22aa4b8c6c1760f2fa))
* **Cron utilities:** Allow `from` prefix for day-of-week range ([5c241e5](https://github.com/stencila/stencila/commit/5c241e5e73ee99adc32572f06b883af6a554a733))
* **Cron utilities:** Allow for doy of week ranges in phrases ([8410063](https://github.com/stencila/stencila/commit/8410063982ba4c4b77d68468489790d846fdd31f))
* **Cron utilities:** Allow for hour ranges and improve parsing of timezones ([63c30f9](https://github.com/stencila/stencila/commit/63c30f90d59b1c5bb570be2a1d71352626dafd63))
* **CSL codec:** First iteration of codec for CSL JSON ([879308a](https://github.com/stencila/stencila/commit/879308a59726b33dccb24f5d15b6ce7d79fdcdae))
* **Docker:** Add `builder` image and CNB stack images ([e5ce44b](https://github.com/stencila/stencila/commit/e5ce44bd0f6bd6ee125dff2170a5e275edce7f21))
* **Docker:** Add `stencila/buildpacks` image ([665b8de](https://github.com/stencila/stencila/commit/665b8dec09c29656d0e9604ee0a90d741cc8c77b))
* **Dockerfile buildpack:** Add a buildpack for projects with a `Dockerfile` ([030b89f](https://github.com/stencila/stencila/commit/030b89fa1ce7309b1028b69f004a69d73894c117))
* **Documents:** Add `detect` CLI command ([ee255f6](https://github.com/stencila/stencila/commit/ee255f600bebec90451a2fd19f1d86a50870d09e))
* **DOI provider:** Add `enrich` method ([0ce18e0](https://github.com/stencila/stencila/commit/0ce18e00bfeb12efec517503fd827f2543ed3c08))
* **DOI provider:** Add initial iteration of DOI provider ([b6ac52f](https://github.com/stencila/stencila/commit/b6ac52feebbebc98f1eeacf0dac3fc0d00c96f5b))
* **Events:** Add specific `subscribe_to_interrupt` function and allow for bounded channel senders ([4f73e22](https://github.com/stencila/stencila/commit/4f73e226b04491960c72d4e5e4a05371100e09f0))
* **Filesystem utilities:** Add `copy_dir_all` function ([46b6f5f](https://github.com/stencila/stencila/commit/46b6f5f85e39eee125d012db0fe319fd09eda7a6))
* **Filesystem utils:** Add `copy_if_exists` function ([926500b](https://github.com/stencila/stencila/commit/926500b754bd0aaa2d60a9935df88e20f993d147))
* **GDrive provider:** Import folders ([9ea0128](https://github.com/stencila/stencila/commit/9ea0128b2c7471ee4c21785c53c21ae063bcb2db))
* **GitHub and Gitlab providers:** Allow leading https:// to be omitted from identifiers ([dc6ca25](https://github.com/stencila/stencila/commit/dc6ca2590c5fad2b9120204d6a3c90d1c5c912de))
* **GitHub Provider:** Initial iteration of `import` ([b795d2d](https://github.com/stencila/stencila/commit/b795d2dfdbad7262cb4a212067960cb661516ff5))
* **Gitlab provider:** Initial iteration of provider for Gitlab ([50a40f4](https://github.com/stencila/stencila/commit/50a40f4e255887b5060b70e498d64c383056be86))
* **Google Drive provider:** Initial implementations of `import` and `sync` methods ([0352cf2](https://github.com/stencila/stencila/commit/0352cf28ce57e976b82e11994f04e666f46514fa))
* **Google Drive provider:** Initial iteration of a provider for Google Drive ([08626d5](https://github.com/stencila/stencila/commit/08626d56274dfa3f7b260472e9c9c9f6a31c507c))
* **Hitlab provider:** Initial implementation of `sync` function ([57cad2c](https://github.com/stencila/stencila/commit/57cad2cc144c52562c2c59eb7e3528854dd6a430))
* **HTTP provider:** Initial iteration of a provider for importing fom HTTP/S urls ([5facfd6](https://github.com/stencila/stencila/commit/5facfd6e63715d7dcff943626db74ab8b1a7969a))
* **HTTP utilities:** Add `post` and `delete` functions ([afd0092](https://github.com/stencila/stencila/commit/afd00923e5ac50fbaf2cb4b1ead0f63608580687))
* **HTTP utilities:** Expose `get_response` ([e7f2cea](https://github.com/stencila/stencila/commit/e7f2cea828efc2a07ea783abf6e648ffb8d3365f))
* **HTTP utils:** Add `get_json_with` function ([f04f589](https://github.com/stencila/stencila/commit/f04f589591e53f2746e29448920a8a2dfc77e3da))
* **Node addresses:** Add `add_name` and `add_index` methods ([257d59d](https://github.com/stencila/stencila/commit/257d59d68f8fac21fc013a8aae6793535e66f2b1))
* **Node buildpack:** Implement `detect` and `build` methods ([25be532](https://github.com/stencila/stencila/commit/25be53280794a21c6d3926484da85906a3664c1c))
* **Node trees:** Add `walk` and `walk_mut` to `Pointable` trait ([c719bdb](https://github.com/stencila/stencila/commit/c719bdb5be93053b71358613b846761c877496c6))
* **Pack binary:** Add `binary-pack` crate for installing and calling Pack ([60f83b3](https://github.com/stencila/stencila/commit/60f83b3db0a1786353593b72263fc27f604523ad))
* **Podman binary:** Add `podman` spec for building container images ([0ba0180](https://github.com/stencila/stencila/commit/0ba0180b3951027a959a9a0a63352ad4bc23a184))
* **Poetry binary:** Add binary for Python `poetry` ([e189de6](https://github.com/stencila/stencila/commit/e189de690f99d396142eb846c0c3e1eacf508887))
* **Provider tokens:** Obtain and refresh provider access tokens ([1110b54](https://github.com/stencila/stencila/commit/1110b5411919847a0e387b2b2c18cbe8fbe325a7))
* **Provider trait:** Add `detect`, `identify` and `enrich` methods ([aab7b4e](https://github.com/stencila/stencila/commit/aab7b4e533149574c1dbfb221adc6138ba39fc34))
* **Provider:** Add synchronization mode option ([7eed6ae](https://github.com/stencila/stencila/commit/7eed6ae6903c2ec6e6afa97c9aefc0d6fd3f40c6))
* **Providers:** Add `schedule` method ([ad31274](https://github.com/stencila/stencila/commit/ad31274c74d17f903f05d8b79f5d531e0eb3b17d))
* **Providers:** Add import function; give all provers access to codecs for conversion during import ([9f8caea](https://github.com/stencila/stencila/commit/9f8caeab86fb5d592ba3776e4e2684913b5a8f9f))
* **Python binary:** Do not require `asdf` to get list of binaries ([a251feb](https://github.com/stencila/stencila/commit/a251febc58a74fc24c87949ac514d1737516d8f7))
* **Python buildpack:** Implement build layers installing Python and PyPI packages ([3828a51](https://github.com/stencila/stencila/commit/3828a512b73edb7af7a8deb14b13ac083bf89868))
* **R buildpack:** Initial implementation of `build` method ([6add498](https://github.com/stencila/stencila/commit/6add49841ff903e50004e14fa1835b0b2ce2f05b))
* **Server utilities:** Add common dependencies and utilities for servers ([ed8ec29](https://github.com/stencila/stencila/commit/ed8ec29cb922621b561452ae7bf373c3c284524c))
* **Sources:** Keep track of running state and start newly added sources accordingly ([ff397b5](https://github.com/stencila/stencila/commit/ff397b56c8f0fafea10fc1f40d8d4594840fb6fb))
* **Stencila buildpack:** Add buildpack for `stencila` CLI ([488d369](https://github.com/stencila/stencila/commit/488d369868e99b7da47135d4ef031a3a333345e9))
* **UUIDs:** Add `generate_num` function for generating longer ids than default ([24dfd70](https://github.com/stencila/stencila/commit/24dfd709d922c187a8875e677d44f1b1ef4cc9bf))


### Performance Improvements

* **Binary:** Check that path exists before attempting to get version ([8ceb2e3](https://github.com/stencila/stencila/commit/8ceb2e3d68a54f14b8fe392e8cc85dc38a3048fa))

# [1.1.0](https://github.com/stencila/stencila/compare/v1.0.5...v1.1.0) (2022-02-27)


### Bug Fixes

* **dependencies:** update rust crate eyre to v0.6.6 ([d92f606](https://github.com/stencila/stencila/commit/d92f606f4823d8d281a646c2a8ea9277cb2eeb5a))
* **dependencies:** update rust crate handlebars to 4.2.1 ([c95a51b](https://github.com/stencila/stencila/commit/c95a51b5b27b81e454aed7ac3cd2abca61a7604e))
* **dependencies:** update rust crate human_name to 1.0.3 ([e41597b](https://github.com/stencila/stencila/commit/e41597bf7250cbbb1eb7b7c29e04e6db564629ce))
* **ELife:** Adjust small font size to match brand styles ([51b8feb](https://github.com/stencila/stencila/commit/51b8feb1de9e9345b3e971052b19177a00372cfe))
* **Elife:** Refine theme styles and update for new encoding ([45d0994](https://github.com/stencila/stencila/commit/45d0994cbbd6bb60c43aa08b2e504249841cb94d))
* **HTML encoding:** Add support for encoding `CreativeWork` ([0d1217d](https://github.com/stencila/stencila/commit/0d1217d267de97b98fa0a95a6b01d4750f538b98))
* **HTML Microdata:** Add itemtype attribute when encoding Organizations ([39e7f34](https://github.com/stencila/stencila/commit/39e7f34b5841da67228d165d8e926e9c1ab42201))
* **HTML:** Ensure email icons act as links ([ccbc61a](https://github.com/stencila/stencila/commit/ccbc61a81250a2bb96e2e6c04de717d795ec210b))
* **Markdown encoding:** Add support for encoding `CreativeWork` ([4013bea](https://github.com/stencila/stencila/commit/4013bea84e5e6ad1efa90e2f8d1ac20b0f8b0a4d))
* **Node execution:** Do not panic if `node_info` is not available ([c9929c2](https://github.com/stencila/stencila/commit/c9929c25d15deec95cdba23d759ac75dabc873b5))
* **Node pointers:** Add `content` a pointeable field of `CreativeWork` ([0d92ab3](https://github.com/stencila/stencila/commit/0d92ab3abcce3ba6f4ee732ec11e56c66b90287f))
* **Node:** Add address property to Slot type definition ([2804b3a](https://github.com/stencila/stencila/commit/2804b3ad9f694aa81cb806b991402fc432d16c6d))
* **Patch:** Prefix JSON patches with parent slot address ([844963b](https://github.com/stencila/stencila/commit/844963bfec0a2a8759d2c212216b9106ae170c9a))
* **Patch:** Update type definition to match behaviour ([50d2713](https://github.com/stencila/stencila/commit/50d271347cb425fd04461faf15985486019aaf23))
* **Primitive:** Remove undefined from list of primitives ([c17c0c3](https://github.com/stencila/stencila/commit/c17c0c37c9ff169f5c20c6d72620ccc31ebe5ec8))
* **Schema:** Fix use of `$ref`s so Rust bindings are correct; insert primitive types into `Node` at build time ([67a2800](https://github.com/stencila/stencila/commit/67a2800e5e58bd2fc6aabbb3168233bab7d6b4b0))
* **Schema:** Move `Entity` back to top of `Node` list ([67080da](https://github.com/stencila/stencila/commit/67080daed63971956c858384642b8ef4bd5cadf7))
* **Schema:** Update URLs and property names in `microdata` and `jsonld` modules ([2f4fc17](https://github.com/stencila/stencila/commit/2f4fc17adec1d7946e2cb63aa831bad1e64865b2))
* **Schema:** Use `type` instead of `interface` for schema types ([63d3f7c](https://github.com/stencila/stencila/commit/63d3f7c5aa124479a9cbe95d8afd114cd9345f89))
* **Stencila:** Refine theme styles and update for new encoding ([eb46981](https://github.com/stencila/stencila/commit/eb46981205bd35de614a32d6f63a656da1a1a742))
* **Themes:** Re-add missing PostCSS plugin ([73ad903](https://github.com/stencila/stencila/commit/73ad9036ee0e06286d34817c7de54ff1a624a852))
* **Themes:** Update Microdata URLs and property names ([294f511](https://github.com/stencila/stencila/commit/294f511a5e7df44c4de56c0e1e773c2927d8c4ec))
* **Tufte:** Refine theme styles and update for new encoding ([0a74aa2](https://github.com/stencila/stencila/commit/0a74aa2996448d7539f81af01a60f4d61b85904b))
* **Web:** Fix build:browser command ([ff5d96e](https://github.com/stencila/stencila/commit/ff5d96e0d9cc775a2f7a07643bbc50c12402cfeb))
* **Web:** Fix consumption of library from other projects ([b877c85](https://github.com/stencila/stencila/commit/b877c85eed1b526ccfdf4334a025ce7be92d57fe))
* **Web:** Update Microdata URLs ([89f261a](https://github.com/stencila/stencila/commit/89f261a20029e01b06c7179c83689b2f523f2b25))
* **Wilmore:** Refine theme styles and update for new encoding ([6110970](https://github.com/stencila/stencila/commit/6110970cc0e3cf9ac2d5146e2c45dda7d6811c78))


### Features

* **Patch:** Allow passing a custom patch handler ([db6ea87](https://github.com/stencila/stencila/commit/db6ea877888b5f8ccd6ad082a7e150c102a51a62))
* **Patch:** Export patch functions and type definitions ([c72b569](https://github.com/stencila/stencila/commit/c72b56931c1845abfc723d96b3229e468f030a2a))
* **Schema:** Introduce Primitive type ([7514a16](https://github.com/stencila/stencila/commit/7514a16f3a9e95fad3343e41082e253b361ddaf8))
* **Web client:** Expose `load` and `dump` functions for documents ([cacbb15](https://github.com/stencila/stencila/commit/cacbb1515d448b7e0c9e327297c6e6aeda598249))
* **Web:** Export Patch and Client TypeScript types ([f543832](https://github.com/stencila/stencila/commit/f543832578aecdcd98f1e6e27401ccff85abe127))
* **Web:** Expose `Document::create` to `web` client ([79d4821](https://github.com/stencila/stencila/commit/79d4821deb4399fa6fc79613b7a40f437d6eaf0e))
* **Web:** Expose helper for generating node identifiers ([6752a01](https://github.com/stencila/stencila/commit/6752a0185eaf96da56b05ef60daeac337ed221e3))

# [1.1.0](https://github.com/stencila/stencila/compare/v1.0.5...v1.1.0) (2022-02-26)


### Bug Fixes

* **dependencies:** update rust crate eyre to v0.6.6 ([d92f606](https://github.com/stencila/stencila/commit/d92f606f4823d8d281a646c2a8ea9277cb2eeb5a))
* **dependencies:** update rust crate handlebars to 4.2.1 ([c95a51b](https://github.com/stencila/stencila/commit/c95a51b5b27b81e454aed7ac3cd2abca61a7604e))
* **dependencies:** update rust crate human_name to 1.0.3 ([e41597b](https://github.com/stencila/stencila/commit/e41597bf7250cbbb1eb7b7c29e04e6db564629ce))
* **ELife:** Adjust small font size to match brand styles ([51b8feb](https://github.com/stencila/stencila/commit/51b8feb1de9e9345b3e971052b19177a00372cfe))
* **Elife:** Refine theme styles and update for new encoding ([45d0994](https://github.com/stencila/stencila/commit/45d0994cbbd6bb60c43aa08b2e504249841cb94d))
* **HTML encoding:** Add support for encoding `CreativeWork` ([0d1217d](https://github.com/stencila/stencila/commit/0d1217d267de97b98fa0a95a6b01d4750f538b98))
* **HTML Microdata:** Add itemtype attribute when encoding Organizations ([39e7f34](https://github.com/stencila/stencila/commit/39e7f34b5841da67228d165d8e926e9c1ab42201))
* **HTML:** Ensure email icons act as links ([ccbc61a](https://github.com/stencila/stencila/commit/ccbc61a81250a2bb96e2e6c04de717d795ec210b))
* **Markdown encoding:** Add support for encoding `CreativeWork` ([4013bea](https://github.com/stencila/stencila/commit/4013bea84e5e6ad1efa90e2f8d1ac20b0f8b0a4d))
* **Node execution:** Do not panic if `node_info` is not available ([c9929c2](https://github.com/stencila/stencila/commit/c9929c25d15deec95cdba23d759ac75dabc873b5))
* **Node pointers:** Add `content` a pointeable field of `CreativeWork` ([0d92ab3](https://github.com/stencila/stencila/commit/0d92ab3abcce3ba6f4ee732ec11e56c66b90287f))
* **Node:** Add address property to Slot type definition ([2804b3a](https://github.com/stencila/stencila/commit/2804b3ad9f694aa81cb806b991402fc432d16c6d))
* **Patch:** Prefix JSON patches with parent slot address ([844963b](https://github.com/stencila/stencila/commit/844963bfec0a2a8759d2c212216b9106ae170c9a))
* **Patch:** Update type definition to match behaviour ([50d2713](https://github.com/stencila/stencila/commit/50d271347cb425fd04461faf15985486019aaf23))
* **Primitive:** Remove undefined from list of primitives ([c17c0c3](https://github.com/stencila/stencila/commit/c17c0c37c9ff169f5c20c6d72620ccc31ebe5ec8))
* **Schema:** Fix use of `$ref`s so Rust bindings are correct; insert primitive types into `Node` at build time ([67a2800](https://github.com/stencila/stencila/commit/67a2800e5e58bd2fc6aabbb3168233bab7d6b4b0))
* **Schema:** Move `Entity` back to top of `Node` list ([67080da](https://github.com/stencila/stencila/commit/67080daed63971956c858384642b8ef4bd5cadf7))
* **Schema:** Update URLs and property names in `microdata` and `jsonld` modules ([2f4fc17](https://github.com/stencila/stencila/commit/2f4fc17adec1d7946e2cb63aa831bad1e64865b2))
* **Schema:** Use `type` instead of `interface` for schema types ([63d3f7c](https://github.com/stencila/stencila/commit/63d3f7c5aa124479a9cbe95d8afd114cd9345f89))
* **Stencila:** Refine theme styles and update for new encoding ([eb46981](https://github.com/stencila/stencila/commit/eb46981205bd35de614a32d6f63a656da1a1a742))
* **Themes:** Re-add missing PostCSS plugin ([73ad903](https://github.com/stencila/stencila/commit/73ad9036ee0e06286d34817c7de54ff1a624a852))
* **Themes:** Update Microdata URLs and property names ([294f511](https://github.com/stencila/stencila/commit/294f511a5e7df44c4de56c0e1e773c2927d8c4ec))
* **Tufte:** Refine theme styles and update for new encoding ([0a74aa2](https://github.com/stencila/stencila/commit/0a74aa2996448d7539f81af01a60f4d61b85904b))
* **Web:** Fix build:browser command ([ff5d96e](https://github.com/stencila/stencila/commit/ff5d96e0d9cc775a2f7a07643bbc50c12402cfeb))
* **Web:** Fix consumption of library from other projects ([b877c85](https://github.com/stencila/stencila/commit/b877c85eed1b526ccfdf4334a025ce7be92d57fe))
* **Web:** Update Microdata URLs ([89f261a](https://github.com/stencila/stencila/commit/89f261a20029e01b06c7179c83689b2f523f2b25))
* **Wilmore:** Refine theme styles and update for new encoding ([6110970](https://github.com/stencila/stencila/commit/6110970cc0e3cf9ac2d5146e2c45dda7d6811c78))


### Features

* **Patch:** Allow passing a custom patch handler ([db6ea87](https://github.com/stencila/stencila/commit/db6ea877888b5f8ccd6ad082a7e150c102a51a62))
* **Patch:** Export patch functions and type definitions ([c72b569](https://github.com/stencila/stencila/commit/c72b56931c1845abfc723d96b3229e468f030a2a))
* **Schema:** Introduce Primitive type ([7514a16](https://github.com/stencila/stencila/commit/7514a16f3a9e95fad3343e41082e253b361ddaf8))
* **Web client:** Expose `load` and `dump` functions for documents ([cacbb15](https://github.com/stencila/stencila/commit/cacbb1515d448b7e0c9e327297c6e6aeda598249))
* **Web:** Export Patch and Client TypeScript types ([f543832](https://github.com/stencila/stencila/commit/f543832578aecdcd98f1e6e27401ccff85abe127))
* **Web:** Expose `Document::create` to `web` client ([79d4821](https://github.com/stencila/stencila/commit/79d4821deb4399fa6fc79613b7a40f437d6eaf0e))
* **Web:** Expose helper for generating node identifiers ([6752a01](https://github.com/stencila/stencila/commit/6752a0185eaf96da56b05ef60daeac337ed221e3))

## [1.0.5](https://github.com/stencila/stencila/compare/v1.0.4...v1.0.5) (2022-02-15)


### Bug Fixes

* **dependencies:** update dependency @codemirror/view to ^0.19.42 ([26bb6f7](https://github.com/stencila/stencila/commit/26bb6f757a00de60db548ace4edb0622f2dd366d))
* **dependencies:** update dependency @reduxjs/toolkit to v1.7.2 ([afdcf3f](https://github.com/stencila/stencila/commit/afdcf3f2be1275d4aa29ea16dc6586da2cdc6216))
* **dependencies:** update dependency electron-log to v4.4.6 ([f6c7b36](https://github.com/stencila/stencila/commit/f6c7b36ac0b4d5157c4c2a34f83de3b38b718b0b))

## [1.0.4](https://github.com/stencila/stencila/compare/v1.0.3...v1.0.4) (2022-02-02)


### Bug Fixes

* **dependencies:** update dependency rpc-websockets to ^7.4.17 ([0034ba0](https://github.com/stencila/stencila/commit/0034ba041931bca08a4279328f2f32924c02e006))
* **dependencies:** update rust crate bollard to 0.11.1 ([2c17caa](https://github.com/stencila/stencila/commit/2c17caab1e86f34a98e206116bd0ad14f70bb5e3))
* **dependencies:** update rust crate chromiumoxide to 0.3.4 ([017fbba](https://github.com/stencila/stencila/commit/017fbbae69d0118dee0cdfb05295ef4404cddc26))

## [1.0.3](https://github.com/stencila/stencila/compare/v1.0.2...v1.0.3) (2022-01-31)


### Bug Fixes

* **dependencies:** update dependency i18next to v21.6.10 ([02cbd46](https://github.com/stencila/stencila/commit/02cbd4615dbd88224d926e8419bbae72c96795a9))

## [1.0.2](https://github.com/stencila/stencila/compare/v1.0.1...v1.0.2) (2022-01-31)


### Bug Fixes

* **dependencies:** update dependency @stencila/components to v0.50.3 ([88bb419](https://github.com/stencila/stencila/commit/88bb4192b72eabca1d2f80a1348a9dbb0be27b03))
* **dependencies:** update dependency fp-ts to v2.11.8 ([90d94c6](https://github.com/stencila/stencila/commit/90d94c656efb7205fd31952c65d382668a9e7372))

## [1.0.1](https://github.com/stencila/stencila/compare/v1.0.0...v1.0.1) (2022-01-27)


### Bug Fixes

* **dependencies:** update docusaurus monorepo to v2.0.0-beta.15 ([d53c1bb](https://github.com/stencila/stencila/commit/d53c1bb0ad52a7a9db32f4a4ac0482b8a8bd41ac))

# [1.0.0](https://github.com/stencila/stencila/compare/v0.142.0...v1.0.0) (2022-01-27)


### Bug Fixes

* Add additionalProperties:false ([fd6b309](https://github.com/stencila/stencila/commit/fd6b309a42619d452c94175b5b923a26784a29bb))
* add default value for type ([1e40240](https://github.com/stencila/stencila/commit/1e40240eda12caaea7a122d491803de1bd67178d))
* add docs and refine schema for Person ([7979ace](https://github.com/stencila/stencila/commit/7979ace30dc069f1d700c976b55e753b0548b902))
* add ImageObject to InlineContent ([c7efdd0](https://github.com/stencila/stencila/commit/c7efdd0e23b3b86ebaecdec8b2de4160b972f7f2))
* add Link to InlineContent ([88ece14](https://github.com/stencila/stencila/commit/88ece14976f02b52cc5f3b8a625652aa9a8a8a03))
* add missing `[@id](https://github.com/id)`s for consistency with schema.org ([1135100](https://github.com/stencila/stencila/commit/1135100e77e2336e129c1e462c4ee9083ef1c6c5))
* add role and status keywords to all schemas ([4a00940](https://github.com/stencila/stencila/commit/4a009400154726b219232b3faca278cd3aa4f503))
* Added conversion of ndarray to list for JSON encoding ([f433e3d](https://github.com/stencila/stencila/commit/f433e3d513dfd0673c3fe6b3a6999a7c2d86a7b1))
* Added listen arg to JS manifest ([e9b5716](https://github.com/stencila/stencila/commit/e9b57167b98e3a4914a2d28270d4c33ddbd022b1))
* Added minimist and logga as dependencies ([8c28196](https://github.com/stencila/stencila/commit/8c281969a2b936cdf1b648769920da4692d66c83))
* added pattern for telephone number for the contact point ([17b04c6](https://github.com/stencila/stencila/commit/17b04c66d6ab2cb6656cbb5effcef9cedad6316f))
* additionalItems should be additionalProperties ([0ef941c](https://github.com/stencila/stencila/commit/0ef941cb831e83c96c16b934ddc2ce936c4a8716))
* **Array and string validators:** Use integer for property types where appropriate ([866423e](https://github.com/stencila/stencila/commit/866423eefd32670dd66e73773cd5e3ac675740af))
* **ArrayValidator:** Use more specific name to avoid clash with items ([a27039f](https://github.com/stencila/stencila/commit/a27039f4fbf105f6ed29a5be7a639f8b6b12b1d9))
* **Article:** Do not require authors and title ([17cbe10](https://github.com/stencila/stencila/commit/17cbe10f95f7746497d37de461db9f7cca07a492))
* **Article:** Narrow content to BlockContent types ([ebc4560](https://github.com/stencila/stencila/commit/ebc45600cccad68fbabbb83562ac72d4c660f64e))
* **BlockContent:** Add CodeBlock and CodeChunk ([5b09124](https://github.com/stencila/stencila/commit/5b09124b2b1e717af1f14fe8f6341569d17d4e99))
* **BlockContent:** Add Figure and Collection as valid types ([2e0d0bb](https://github.com/stencila/stencila/commit/2e0d0bb4f1adcc22c4b8ae83d0e40c9f12baef90))
* **BlockContent:** Add ListItem to BlockContent type ([53b6d8d](https://github.com/stencila/stencila/commit/53b6d8d9594d5c0154fccd3051a98d3106c0f9ed))
* **BlockContent:** Remove ListItem from block content ([b904684](https://github.com/stencila/stencila/commit/b9046842a188d44599a6da0eb45a17c86eabb2fc))
* **Build:** Add missing TypeScript types to fix TypeGuard usage ([f57d055](https://github.com/stencila/stencila/commit/f57d05559759a7217dec96c191da772e8917449f))
* **Build:** Add outDir option to fix module distribution ([05b1bac](https://github.com/stencila/stencila/commit/05b1bac8b32d21e55f3906cb8cca7e4091facb55))
* **Build:** Avoid use of promisify ([7dd52a5](https://github.com/stencila/stencila/commit/7dd52a583300ab32db983f669ac637a1c979a7e5)), closes [/travis-ci.org/stencila/executa/jobs/659007810#L684](https://github.com//travis-ci.org/stencila/executa/jobs/659007810/issues/L684)
* **Build:** Expose TypeScript files in module distribution ([a985686](https://github.com/stencila/stencila/commit/a98568683c7b0d5844931b966143fb0726d0d826))
* **Build:** Re-run CI to fix missing v0.46.1 NPM release ([4c847f0](https://github.com/stencila/stencila/commit/4c847f03bff6d52636b3f8a58da4bb44f0d69cc1)), closes [#220](https://github.com/stencila/stencila/issues/220)
* **Build:** Remove internal links to experimental schemas ([b85f570](https://github.com/stencila/stencila/commit/b85f570773e8f92820ea134dd0b4f2d99c2780ff))
* **Build:** Specify directory for type declarations ([9637465](https://github.com/stencila/stencila/commit/96374656686e8ca78ac4c1eab0ab4442cd0a365c))
* Capitalize folder names for better integration with help site ([cbec688](https://github.com/stencila/stencila/commit/cbec688ac01f14829c26c91943fb1d97d52b32f7))
* changes and fixes to CreativeWork ([f209d40](https://github.com/stencila/stencila/commit/f209d40b3356529bb703d2b0d159d4f10c4c1209))
* changes in cardinality and corrections to tests ([a5258fc](https://github.com/stencila/stencila/commit/a5258fcc31b6d1257e57627fc6fc87b3fd5a95a0))
* changes to Datatable and related schemas ([837112c](https://github.com/stencila/stencila/commit/837112c5f9742b9e63a969cdaa46ddb20f80dcde))
* **CI:** Avoid package.json regressions when installing on CI ([3560fc6](https://github.com/stencila/stencila/commit/3560fc6a0511b99e9a54ce89f712ea790b307db7))
* **CI:** Avoid package.json regressions when installing on CI ([fcb0614](https://github.com/stencila/stencila/commit/fcb0614b52d9b4187540aeb16856699ec8649911))
* **CI:** Fix config for docs and trigger release ([d52239b](https://github.com/stencila/stencila/commit/d52239bb8852139b1f324b9535542bf177f1a3ab))
* **Citation intent:** Rename schema file ([9a77e54](https://github.com/stencila/stencila/commit/9a77e5403d61387ab473c19b4ed9e70a4f088837))
* **CitationTypeEnumeration:** Excludes members that are related to citation distance ([dbfcd12](https://github.com/stencila/stencila/commit/dbfcd1288807b0772baaac5274179c238b36db28))
* **CitationTypeEnumeration:** Use correct title and file extension ([4d9ca2b](https://github.com/stencila/stencila/commit/4d9ca2b4df4f1e24507c023ae751ed5c03b202ce))
* **Cite:** Alter citation modes; add docs ([21acf0c](https://github.com/stencila/stencila/commit/21acf0c64caa83588cbf5c2325b717475d23e813))
* **Cite:** Rename to citationPrefix and citationSuffix ([379dffc](https://github.com/stencila/stencila/commit/379dffcbfa62e7dff0987bd19a347a816cad1faa))
* **Cite:** Use PascalCase for enumeration variants ([fa9a413](https://github.com/stencila/stencila/commit/fa9a413bd1168d2315d6f62869cdde719cfa3bdb))
* **Claim:** Add Claim to list of valid BlockContent elements ([fd7a01e](https://github.com/stencila/stencila/commit/fd7a01e4b5f67e7011193b18e306ef822d30a78e))
* **Claim:** Use schema id; order properties alphabetically ([f9d2e67](https://github.com/stencila/stencila/commit/f9d2e6727fd0117564d68be79599262b16d20620))
* cleaninig up naming mess ([0d2f042](https://github.com/stencila/stencila/commit/0d2f042ad979ac60c0eaa6f3fb70a7faf301eaf8))
* cleaninig up naming mess ([58138e6](https://github.com/stencila/stencila/commit/58138e669312227c55c3ae5c0a903856e2dbe818))
* cleanup requests when resolved ([57ff010](https://github.com/stencila/stencila/commit/57ff01000909c165b4086e6fbb0c6095114cacb5))
* **Client.py:** spelling ([3dff445](https://github.com/stencila/stencila/commit/3dff44578163b88f0b1c49bdc52a9fc66bb86380))
* **CodeError:** Match required key to property name ([d5fb248](https://github.com/stencila/stencila/commit/d5fb24816b62ed999b5920ec7371333bf8e87bf8)), closes [/travis-ci.org/github/stencila/thema/builds/730301506#L1031](https://github.com//travis-ci.org/github/stencila/thema/builds/730301506/issues/L1031)
* **CodeError:** Message required; rename kind to errorType ([0ab58c0](https://github.com/stencila/stencila/commit/0ab58c06e2ba88dfae7fcd68cb94fcf2df1bb013))
* **CodeError:** Modify prop names; errorType comment ([e53d56b](https://github.com/stencila/stencila/commit/e53d56bb5164d985abd43aa3d71930fdeeaded44))
* **CodeExecutable:** Remove `CodeExpression` variant from `codeDependencies` ([294e606](https://github.com/stencila/stencila/commit/294e606649078b7fd092ad7489a70a796694efa2))
* **Code:** Refactor code related classes ([deb1c51](https://github.com/stencila/stencila/commit/deb1c51515153377855cb2b38231a21336713930)), closes [#92](https://github.com/stencila/stencila/issues/92)
* **Code:** Revert to `programmingLanguage` for consistency with id ([426bcb5](https://github.com/stencila/stencila/commit/426bcb50f355161f3b950121297285a97730df09))
* **ContactPoint:** Make telephone number prop conistent with Person ([d5e0f87](https://github.com/stencila/stencila/commit/d5e0f874a7fb89c76476cdbd3c1c82b439cb4f85))
* correct filename ([4492664](https://github.com/stencila/stencila/commit/4492664b8447c8015c5d10305af25b4d46ce0c5d))
* **CreativeWork:** Add csi codec to CreativeWork.authors ([60cc14f](https://github.com/stencila/stencila/commit/60cc14f40230f02da6cf5f45268e7fe84d742f6d))
* **CreativeWork:** Allow about to be an array of Things ([665842a](https://github.com/stencila/stencila/commit/665842a66eeaa61dcbb49955c092832daf534554))
* **CreativeWork:** Allow an array of nodes ([a13cbfc](https://github.com/stencila/stencila/commit/a13cbfc349b6a1b6d8931d15bbb77357c29c47ac))
* **CreativeWork:** allow date and date-time formats ([7f4d297](https://github.com/stencila/stencila/commit/7f4d297dc4234dd31ed0fb23d7c8be59c23060d7))
* **CreativeWork:** Make about property refer to ThingTypes ([3d38a3e](https://github.com/stencila/stencila/commit/3d38a3ec02e5b98a36cd42e28817f45c994d0260))
* **CreativeWork:** Move `maintainer` property from `SoftwareSourceCode` to `CreativeWork`. ([0b10689](https://github.com/stencila/stencila/commit/0b10689ba7ab5f40d5f5074e77dd627bd3f0209f))
* **CreativeWork:** Narrow allowed content to arrays of inline or block content or string ([a85fd06](https://github.com/stencila/stencila/commit/a85fd060cee638d6185708bc6c8e1abd75ea9115))
* **CreativeWork:** Use anyOf for maintainer ([1d35af9](https://github.com/stencila/stencila/commit/1d35af9c6bc74acbe9a800d8648d3b3811989b41)), closes [/json-schema.org/understanding-json-schema/reference/array.html#id6](https://github.com//json-schema.org/understanding-json-schema/reference/array.html/issues/id6)
* **CreativeWork:** Use Date for date* properties ([264dc95](https://github.com/stencila/stencila/commit/264dc95abea295ba3d4c902a50c4a7e5e48c8e08))
* **CreativeWork:** Use semicolon separated items for authors, add csi for genre ([56a3bb6](https://github.com/stencila/stencila/commit/56a3bb6c66cdb4df0af773af8c218510289b5aba))
* **DatatableColumn:** Extend Thing to have name property ([d97c997](https://github.com/stencila/stencila/commit/d97c99722e0b785fd538e1306b816be712a843cc))
* **DatatableColumn:** Remove duplicated meta property ([8638638](https://github.com/stencila/stencila/commit/8638638962b213492a5d1d433f1cf41cb4059f7a))
* definitions in schemas ([6feb102](https://github.com/stencila/stencila/commit/6feb102d0bbf2f79ea87e001f21b638cab1f1b78))
* **Dependencies:** Move logga to production deps ([c444747](https://github.com/stencila/stencila/commit/c444747479a9293c07429597d17103c121456a1b))
* **Dependencies:** NPM audit fix ([6f631c8](https://github.com/stencila/stencila/commit/6f631c83f58f57e93de85166a295308f90c45914))
* **dependencies:** update dependency @codemirror/view to ^0.19.40 ([b3b2c2f](https://github.com/stencila/stencila/commit/b3b2c2f3cf94178624e8df4bc6b447aaa0a24f3b))
* **dependencies:** update dependency @stencila/brand to v0.7.26 ([3f8de5f](https://github.com/stencila/stencila/commit/3f8de5f7aaec0c4828244de3c645ee76624c30e7))
* **dependencies:** update dependency electron-log to v4.4.5 ([089a314](https://github.com/stencila/stencila/commit/089a314decb2308e622671fddb0557c0b51ffc11))
* **dependencies:** update rust crate serde to 1.0.126 ([371712e](https://github.com/stencila/stencila/commit/371712e27b21e5b9d7a0dadf9578dba9633e6829))
* **dependencies:** update rust crate serde to 1.0.127 ([4bfa1d5](https://github.com/stencila/stencila/commit/4bfa1d57883a8586b3659ce493995eda1ca21a0d))
* **dependencies:** update rust crate serde to 1.0.130 ([5f9b78a](https://github.com/stencila/stencila/commit/5f9b78ae4e17f8bfdd06d293d343414a8fa23cf2))
* **dependencies:** update rust crate serde to 1.0.132 ([b47af3d](https://github.com/stencila/stencila/commit/b47af3df961f014f3cc1f6aaceba6ee51f0c025a))
* **dependencies:** update rust crate serde_json to 1.0.66 ([819f74b](https://github.com/stencila/stencila/commit/819f74b22296ec13c07bc7eafb512ee4c3c456aa))
* **dependencies:** update rust crate serde_json to 1.0.68 ([745ee8c](https://github.com/stencila/stencila/commit/745ee8c8a2b2de1b186a3d510714496af8b2bb43))
* **dependencies:** update rust crate serde_json to 1.0.73 ([8dab589](https://github.com/stencila/stencila/commit/8dab58976e8fa1831649326dcfa7355ab1ac9c4e))
* **dependencies:** update rust crate serde_with to 1.10.0 ([b328e96](https://github.com/stencila/stencila/commit/b328e9664cb9d7aca183b32505844bb6cc371061))
* **dependencies:** update rust crate serde_with to 1.11.0 ([f4b789f](https://github.com/stencila/stencila/commit/f4b789ff35c711409d2052b358c8c893fd0fca46))
* **dependencies:** update rust crate serde_with to 1.9.4 ([ac06fd3](https://github.com/stencila/stencila/commit/ac06fd30aa4ac3a42345acc973be8ca2e64b2b03))
* **dependencies:** update rust crate strum to 0.23.0 ([2769bf8](https://github.com/stencila/stencila/commit/2769bf8c3b80e9c8d7e0e1ae12f2dd730039400d))
* **Dependencies:** Upgrade to `@stencila/components` 0.50.1 ([a861810](https://github.com/stencila/stencila/commit/a861810dfb26b3447da8ded86bda24ebdfb35237))
* **deps:** npm audit fix ([25a6a6a](https://github.com/stencila/stencila/commit/25a6a6a859f72c4ee796b97cb2808a9694917653))
* **Deps:** npm audit fix ([0af0889](https://github.com/stencila/stencila/commit/0af0889cf13faa8d8a6e9290ae138f6e0f2dd67d))
* **Deps:** NPM audit fix ([d6c500d](https://github.com/stencila/stencila/commit/d6c500d62ec46304d930684d96e0295e137746fb))
* detect if in Node.js ([b65a929](https://github.com/stencila/stencila/commit/b65a9296cf750dd5c7ea5530e3cf7f626223b461))
* Do not use order validation for array properties ([c77f588](https://github.com/stencila/stencila/commit/c77f588d16029e15c3662edbf5791ea988d0b821))
* **Docs:** Add redirect path for CSS ([9d7a977](https://github.com/stencila/stencila/commit/9d7a97790d913948388b06face17b4b3d450530d))
* **Docs:** Fix file names and link paths ([efb8c55](https://github.com/stencila/stencila/commit/efb8c55ef557130efa8749044138654a41761da0))
* **Docs:** Improve Markdown documents and generate category listing ([a522e14](https://github.com/stencila/stencila/commit/a522e14bd595860857811f9ac8a72aa82d21e9cc))
* **Docs:** Substantially refactors and fixes docs generation ([b6c1775](https://github.com/stencila/stencila/commit/b6c1775005253fbc0ce26aabd6c95ad28cd41a62))
* don't use relect metadata when serializing ([a38f090](https://github.com/stencila/stencila/commit/a38f0905ac99e5edaa24d7e324336e289a4ada75))
* **Entity:** Move meta property from Thing to Entity ([c03f3f8](https://github.com/stencila/stencila/commit/c03f3f87422a2bcddbe8893b69c4819a5fbcbc1c)), closes [/github.com/stencila/encoda/pull/177#issuecomment-514822427](https://github.com//github.com/stencila/encoda/pull/177/issues/issuecomment-514822427)
* **Environment:** Remove unused and conflicting source prop ([c41e520](https://github.com/stencila/stencila/commit/c41e52018f16a694e157be5865249d4788b384ab))
* **Executable code nodes:** Make `executeCount` unsigned and clarify docs ([1704980](https://github.com/stencila/stencila/commit/1704980722a5f988cbeeac9e0cd040d6e48f732b))
* **Figure, Table:** Add or update caption and label properties ([34858db](https://github.com/stencila/stencila/commit/34858db2e351fa093cbdb49211cd821a21808e4b))
* **Figure:** Allow caption to be a string for compatability with caption on other types ([1380fd2](https://github.com/stencila/stencila/commit/1380fd2e1ea11b38ba53777ef88574189865ac75))
* Fix version getting in setup.py ([ee6ef34](https://github.com/stencila/stencila/commit/ee6ef341debeb6c15ffa73741017c931628ac6d4))
* fixed and cleaned up some schemas ([eb8712f](https://github.com/stencila/stencila/commit/eb8712fcb80da1d644476c3a3d9092ec87963f12))
* Fixed behaviour of ConstantSchema and EnumSchema in python executor ([c50d5ac](https://github.com/stencila/stencila/commit/c50d5ac7be6471d5b6e26021c44b0f1aefbc011c))
* Fixed floating promise in main() call ([ade2abe](https://github.com/stencila/stencila/commit/ade2abe111557a85cde0791d6799fdcab81badc7))
* fixed messed up names. examples for brand ([4b3aeef](https://github.com/stencila/stencila/commit/4b3aeef9f85950b92c5ca0cc7f75d9b4319d4cff))
* fixed messed up names. examples for brand ([24a248a](https://github.com/stencila/stencila/commit/24a248aa9a1b2eb262539a82e797919ec104dbe0))
* **fix:** fix the fix on array handling ([a2e35cc](https://github.com/stencila/stencila/commit/a2e35cc7b62c2f2562f24e540466289c97a80a40))
* fully remove Text node ([0242947](https://github.com/stencila/stencila/commit/024294752aa90c6ba8a15c524698cd3295fd2531))
* **Function:** Make name optional ([9237114](https://github.com/stencila/stencila/commit/9237114c956c751ac44cb614436e852088d38da0))
* **Function:** Property parameters has local id ([314dce8](https://github.com/stencila/stencila/commit/314dce81225dff0a414920f406422a89bd7d10d4))
* generate schema.json files in built dir ([c97c759](https://github.com/stencila/stencila/commit/c97c7590c1b218fee068b2d9a53868c2c71120a9))
* Git pre-commit hook ([f32823c](https://github.com/stencila/stencila/commit/f32823cfdefd45b5544b87120906921d33693ca0))
* **Heading, ListItem:** Use integer instead of number for properties ([cfcb195](https://github.com/stencila/stencila/commit/cfcb195be857babfb691e4dd88291bfbcf7a27a9))
* **Heading:** Make depth optional, defaulting to 1 ([97c3b7d](https://github.com/stencila/stencila/commit/97c3b7d338b7a08366282a98d41d8f738e4a92ac))
* **Helpers:** Account for change in directory ([4b0e079](https://github.com/stencila/stencila/commit/4b0e0797e7291de5bc6b6b07dff8de90a1497bfc))
* **HttpServer:** make killable (destroy all open sockets) ([5dfdcf6](https://github.com/stencila/stencila/commit/5dfdcf6dcd9bed70240aac3d77bdef18925862ed))
* import Text to SoftwarePackage ([20114f3](https://github.com/stencila/stencila/commit/20114f36fd6107646881979f9afde427dc533756))
* improve generation of jsonld ([6f0093a](https://github.com/stencila/stencila/commit/6f0093ae14e94c163bad25819a58bf964bcb13f0))
* improve type enums in .schema.json ([b8bb10b](https://github.com/stencila/stencila/commit/b8bb10baa92b497b2f585252b8d5b91166c025e1))
* **Inline Content:** Add audio, media and video objects; reorder primitives ([de6cfd5](https://github.com/stencila/stencila/commit/de6cfd534f9985218e87648ed525274f1ffaa7e0))
* **InlineContent:** Add array and object to valid inline content ([7483e80](https://github.com/stencila/stencila/commit/7483e80a9b3356603402fd3e68e425eed410e496))
* **InlineContent:** Add Note and ordering ([aa370b6](https://github.com/stencila/stencila/commit/aa370b665f2fd43dd00e32b96838df33bce0d41c))
* **InlineContent:** Remove  MediaObject from inline content ([010efad](https://github.com/stencila/stencila/commit/010efad536a6d49a8450218d1fc116742cc56dc4))
* **InlineContent:** Remove `Array` and `Object` from `InlineContent` ([a844439](https://github.com/stencila/stencila/commit/a844439ad0be31d544b863f741d940ef1ba1fba2)), closes [/github.com/stencila/schema/pull/274#pullrequestreview-687650292](https://github.com//github.com/stencila/schema/pull/274/issues/pullrequestreview-687650292)
* **Items prop:** Use `schema:itemListElement` for all `items` properties ([4df5443](https://github.com/stencila/stencila/commit/4df544312635fbe85dba9427b9cb0a45443184a3))
* **JavaScript & TypeScript parsers:** Use `Declare` relation where appropriate ([b5fcfa6](https://github.com/stencila/stencila/commit/b5fcfa64f05f51ba819ac3a9e936ff00470bc3f4))
* JS and Py interpreters no longer return arrays in JSON RCP response ([63cfda7](https://github.com/stencila/stencila/commit/63cfda7ca29f2b2eaa47de9177340b73713be28a))
* **JSON Schema:** Check for conflicting names and `[@id](https://github.com/id)`s ([645f736](https://github.com/stencila/stencila/commit/645f73669862b766482e3d41cbdec360a3e3c660))
* **JSON Schema:** Ensure defintions are inherited ([5de74e1](https://github.com/stencila/stencila/commit/5de74e14a181caeabd09825c763981e02fb5aad5))
* **JSON Schema:** Only add definitions if necessary ([dfa59cb](https://github.com/stencila/stencila/commit/dfa59cb9572df7ebe55908a9ea4202c3fac04bb2))
* **JSON Schemas:** Fix source URL and apply category to union types ([05aa171](https://github.com/stencila/stencila/commit/05aa171a463765d8aac57974122b5a1ffdba9bb2))
* **JSON Schemas:** Fix the base URL for "types schemas" ([10e9b35](https://github.com/stencila/stencila/commit/10e9b3500f58cc5456bea2b274ddee18d1daf811)), closes [#238](https://github.com/stencila/stencila/issues/238)
* **JSON Schema:** Use versioned URL for $id ([9e9ac85](https://github.com/stencila/stencila/commit/9e9ac85ff81e9e148a10e82808a491b3b0742705))
* **JSON-LD:** Add CiTO to context ([3bdfe23](https://github.com/stencila/stencila/commit/3bdfe2320d8bfe9ae79f07fa5181d65883d53507))
* **JSON-LD:** Do not alias [@value](https://github.com/value) to avoid conflict with schema.org/value ([a59ca2e](https://github.com/stencila/stencila/commit/a59ca2e580dc7c1d1923afa59bc02892bf3a6ebe))
* **JSON-LD:** Do not filter out value ([10249e3](https://github.com/stencila/stencila/commit/10249e389a43b3c128839df0ff7616e45f1aafa8))
* **JSON-LD:** Fix build of JSON-LD context ([94c2a5f](https://github.com/stencila/stencila/commit/94c2a5f2e72e222d93cf5aa7de3d83a199902193))
* **JSON-LD:** Generate files for custom types and properties ([46d7cd5](https://github.com/stencila/stencila/commit/46d7cd599063f146fd0ec8eb67ca873f57084ee9))
* **JSON-LD:** Improve generation of JSON-LD context ([0f6fea9](https://github.com/stencila/stencila/commit/0f6fea9d7c845aec24f8f990a95d622a730c47e0))
* **JSON-LD:** Improve JSON-LD context generation ([af2b8e9](https://github.com/stencila/stencila/commit/af2b8e9e53761a20a6914fb34cb60fbbe8a1dcd9))
* **JSON-LD:** Use versioned URL for context ([8b0e153](https://github.com/stencila/stencila/commit/8b0e15317b362629354d26434eb8c10bf5ccfdc4))
* **Kernels:** Add `purge_kernel_from_symbols` to ensure symbols reflect stopped or restarted kernels ([5c398d0](https://github.com/stencila/stencila/commit/5c398d0698c4a5d90bb2236a51f9b72041460f4b))
* **Language bindings:** Flag a property if it is an override ([6bb1ec5](https://github.com/stencila/stencila/commit/6bb1ec506cf241911d5d54de5ea85083f7532485)), closes [/github.com/stencila/schema/pull/97#issuecomment-514400261](https://github.com//github.com/stencila/schema/pull/97/issues/issuecomment-514400261)
* **Language bindings:** Handle enumeration types ([a524c92](https://github.com/stencila/stencila/commit/a524c927ea6a502773affe017ea83e277c0f7424))
* **Language bindings:** Update type bindings ([955fd3b](https://github.com/stencila/stencila/commit/955fd3b798ee272360557a77f5c0c3b8a1c61383))
* **Link:** Add title property to Link ([8d43755](https://github.com/stencila/stencila/commit/8d43755df95e5c242daff592ad53fe7e7d97b448)), closes [/github.com/stencila/encoda/pull/177#issuecomment-514822427](https://github.com//github.com/stencila/encoda/pull/177/issues/issuecomment-514822427)
* **Link:** Use consistent `[@id](https://github.com/id)` for title property ([4ab903d](https://github.com/stencila/stencila/commit/4ab903d0b43c540d1bbc716a780ff2985153c2ff))
* **Link:** Use uri-reference instead of uri ([fdd6b04](https://github.com/stencila/stencila/commit/fdd6b0426d2275d5b336114dd6ea18b952e1f540))
* **ListItem:** Narrow allowed content to arrays of inline or block content ([5c80b17](https://github.com/stencila/stencila/commit/5c80b17177420aa781b1a91130168465c2bd3ecf))
* **List:** Update List & ListItem schemas ([8361a36](https://github.com/stencila/stencila/commit/8361a3618c13acf9f019cc518eb3e4b5680f3278))
* make aliases limited to each type ([ac6b5c3](https://github.com/stencila/stencila/commit/ac6b5c38318e64db52a7c1a7cd50d93a5eefd94d))
* **Math:** mathLanguage is not a schema.org id ([0e2cc61](https://github.com/stencila/stencila/commit/0e2cc61858efdb99470f50dd56030e6e363eb236))
* **Media objects:** Make `mediaType` regex more permissive ([e1d2c21](https://github.com/stencila/stencila/commit/e1d2c2113a84ce2cb428906f4ef1eeae530aad65))
* **MediaObject:** Remove uri format constraint ([92c0871](https://github.com/stencila/stencila/commit/92c0871168e7e84fb5ad2d028121429c03da2d92))
* **Microdata:** Do not use itemscope for primitive nodes ([a598921](https://github.com/stencila/stencila/commit/a598921368805e0bea42c6d0af7d13fdc89c9b2a))
* **Node:** Change ordering so array is last ([17cfdfc](https://github.com/stencila/stencila/commit/17cfdfc5c79aac7db937174b6dc9db505723f1ad))
* **Node:** Expand the `Node` union type to include all entity types ([b658222](https://github.com/stencila/stencila/commit/b658222f540ae107c458e9b5f9902140c3863941))
* Order primitive types consistenctly and always after entities ([810c5da](https://github.com/stencila/stencila/commit/810c5da9fce0cbf391ded9b61afc971c4178e880))
* **Organization, Person:** Allow PostalAddress for address property ([9a01142](https://github.com/stencila/stencila/commit/9a011422b96f331eda54149c119c96aea93e2c74))
* **Organization:** Singular property name; put in alphabetical order. ([27ff502](https://github.com/stencila/stencila/commit/27ff5029e34dea8d877c9577b5aed4e128f0f5c6))
* Package get-stdin added to dependencies ([044fb3e](https://github.com/stencila/stencila/commit/044fb3e81b3dadfb95eeb6fd313d612a66a24812))
* **package-lock.json:** update package-lock ([a0db9c3](https://github.com/stencila/stencila/commit/a0db9c3c0ca45a45200b30642bdfe29445ade446))
* **package.json:** fix main entry ([d817aeb](https://github.com/stencila/stencila/commit/d817aeb914bad06d2c09abfeb56320268cbe4432))
* **Package:** Add custom release message to trigger Python release ([efea733](https://github.com/stencila/stencila/commit/efea733c9bf7e5707356121397796b9dd5399ec5))
* **package:** add index.js to dist ([683cad3](https://github.com/stencila/stencila/commit/683cad375d014ccb7d61088f8672f4ae91af0999))
* **Package:** Export JsonSchema type ([e328278](https://github.com/stencila/stencila/commit/e32827832757c7a8b92d09ffcf728bc85d8054e3)), closes [#240](https://github.com/stencila/stencila/issues/240)
* **Package:** Fix path to types file ([af39983](https://github.com/stencila/stencila/commit/af39983bf008abd545ab98f5009e9af30af59d1f))
* **Package:** Remove unnecessary files from module ([1fe7dbd](https://github.com/stencila/stencila/commit/1fe7dbdaa7e49ced0a0238afb0c123f23746a291))
* **Package:** Rename `schema-interface.ts` so it is packaged ([ebd69d0](https://github.com/stencila/stencila/commit/ebd69d0ed29dd755355cec59e883d76707b7dbaf))
* **Periodical & SoftwareSession:** Use Date ([94cc6ac](https://github.com/stencila/stencila/commit/94cc6acb8184febe05cfcdb962625a8faaa7475c))
* **Periodical:** Rename issn to issns for pluralization consistency ([4eba6ea](https://github.com/stencila/stencila/commit/4eba6ea99368266a857dc3077ce95fa03e777182))
* **Person:** Rename ssv to ssi codec ([d9a6291](https://github.com/stencila/stencila/commit/d9a629130a3ad6d1a2f85a2ab9774172f09a8524))
* **PostalAddress:** Add schema: prefix; add checks for this ([0291760](https://github.com/stencila/stencila/commit/029176086380fc174c572deb439739b57f5c0ada))
* **Primitves:** Refer to internal schema for primitives ([54a8264](https://github.com/stencila/stencila/commit/54a8264575abd9e16ae6bcba549b7610518bd932))
* **Product:** Make `brand` prop consistent with Organization ([f4d2a9f](https://github.com/stencila/stencila/commit/f4d2a9fdb7f60020850b1a14bc93508dad5bb196))
* **PropertyValue:** Narrow schema for value property ([0c058fb](https://github.com/stencila/stencila/commit/0c058fb8ef905483e3238f567c820039d1a76be9))
* **Prose types:** Specifiy category ([6b72da5](https://github.com/stencila/stencila/commit/6b72da529f5b22331ad4af5348cad46f051978a2))
* put properties in alphbetical order; other improvements ([0342ec7](https://github.com/stencila/stencila/commit/0342ec79b26497f23bf6fe83545b168f81dc8580))
* **Py:** Fixed Execution timing to include entire CodeChunk ([44338e5](https://github.com/stencila/stencila/commit/44338e539d11aef3684f5d0126acd0a8872a4681))
* **Python bindings:** Fix spacing and regnerate test snapshots ([7050b5c](https://github.com/stencila/stencila/commit/7050b5cb873e2f63b4360498452410196d182257))
* **Python bindings:** Ignore type for fields that are overrides ([6f80099](https://github.com/stencila/stencila/commit/6f8009937b70efa3ae35d628e4c8769ffa488b06))
* **Python bindings:** Use is not None ([2f41f2a](https://github.com/stencila/stencila/commit/2f41f2ace89c81de8b36453dd4490345e035ade2))
* **Python parser:** Use `Declare` for functions ([60095f7](https://github.com/stencila/stencila/commit/60095f726d6f57b7fa9b2c5277df48108b55450e))
* **Python:** Avoid generating recursive types ([eceb36a](https://github.com/stencila/stencila/commit/eceb36af3e2310711859c62995c7378b19052b56))
* **Quote, QuoteBlock:** Use `cite` instead of `citation` ([cef76af](https://github.com/stencila/stencila/commit/cef76afa7509b3d7662fb2cf4f32f35b5c7c2a5e))
* **R bindings:** Avoid type recursion ([efdae5c](https://github.com/stencila/stencila/commit/efdae5c434450301f8263b54396489db1a203f94))
* **R bindings:** Improve type specs and checking ([1ef3c27](https://github.com/stencila/stencila/commit/1ef3c27dce6b3fa032995a9d6aeb59af7f3826d1))
* **R package:** Update NAMESPACE file ([94beb2a](https://github.com/stencila/stencila/commit/94beb2a24fe1567b8c445385908edee00d7d3310))
* **R typing:** Allow integer values for numeric properties ([d525b06](https://github.com/stencila/stencila/commit/d525b069e0c12ee540e7117a46ab697484116cce))
* **R:** Add include tag so collation order is correct ([3cee6d8](https://github.com/stencila/stencila/commit/3cee6d8bafc98e8359f3799bc4dc7c02fef34f4d))
* **R:** Correct Datatable functions  for new schema ([c50903a](https://github.com/stencila/stencila/commit/c50903a3a886724d6b76eb33cd709f3241bbae08))
* Refactor after rebasing ([f21ad6c](https://github.com/stencila/stencila/commit/f21ad6ceb812bc347075f430d424a0ded4a2b50e))
* refactor required to work with Typescript generation ([7081866](https://github.com/stencila/stencila/commit/70818667fa69d5527799e952b1b633ac07fb0f1e))
* refinements to Table schema for parse/unparser ([f29ea14](https://github.com/stencila/stencila/commit/f29ea1428dea1eeaee2500bc906db1be93fc3306))
* Remove  from name of Markdown files. ([58f90a6](https://github.com/stencila/stencila/commit/58f90a6cee4281238832e42ab8984bae8943fec1))
* remove duplicate definition of value property id ([f2063ee](https://github.com/stencila/stencila/commit/f2063ee26333c9a4f6c85546b281bf123b98c013))
* remove incomplete doc file ([2e07836](https://github.com/stencila/stencila/commit/2e078361d82dfead243cc2be64f6c18786e79e14))
* remove logo from product since brand already has it ([3b1533d](https://github.com/stencila/stencila/commit/3b1533d36f0b7c2c2d8f081a5eebb2fed94c3948))
* remove Package and fix Expression ([b700788](https://github.com/stencila/stencila/commit/b700788fec4aa05fafb5480806ec2163e7c0538a))
* remove Person.contactPoints ([03fb89b](https://github.com/stencila/stencila/commit/03fb89ba3e0afa18fc88356a411225f24586e5c2))
* Remove redudant anyOf and allOf in property schemas ([1957053](https://github.com/stencila/stencila/commit/19570534ab89fad6e947fead9d46850610ea7641))
* Remove redundant name property ([251cca9](https://github.com/stencila/stencila/commit/251cca98234564ccb1e4a15fc2eb12f7ae689daf))
* remove references to Package ([1282c88](https://github.com/stencila/stencila/commit/1282c8808a556ebe60fe8d26ef4abe6208bb88c1))
* Removed invalid example product yaml ([2da22ed](https://github.com/stencila/stencila/commit/2da22edc69a349f133720dfdce508eea7ca0217c))
* Renamed to_dict to object_encode to be more accurate ([6931651](https://github.com/stencila/stencila/commit/6931651d6f93e9e3614d188171bf66093bfdc39d))
* Reorder property type alternatives for improved coercion ([0b15122](https://github.com/stencila/stencila/commit/0b1512248a5a13450e55cb8359e352fce4d2d2d9))
* Replace $extends and remove unecessary use of object ([b24d8e3](https://github.com/stencila/stencila/commit/b24d8e3bdfc78a24d09ef3fa89c8892668a5e284))
* **Review, Comment:** Move comments to CreativeWork ([b9bad70](https://github.com/stencila/stencila/commit/b9bad704385285216393e2878decdfaeec70e302))
* **R:** Fix and improve generated bindings ([cffc5fe](https://github.com/stencila/stencila/commit/cffc5fe36ea376bde5e6dbca43f65126de57dd04))
* **R:** Fix checking of  property types ([0b19165](https://github.com/stencila/stencila/commit/0b191655161628bde17525e88ec12a0b709ab15d))
* **R:** Improve code generation ([9a438f3](https://github.com/stencila/stencila/commit/9a438f3a4674a3a09bfdedeb200ee3442a66b924))
* **R:** Marks property values as scalars where possible ([7b1221e](https://github.com/stencila/stencila/commit/7b1221e3536fc3e143d62b39edb99cabbe9e1fa0))
* **R:** Update NAMESPACE file ([aec2b25](https://github.com/stencila/stencila/commit/aec2b254c236e5355a8aebda2bec948b4858e384))
* **R:** Update NAMESPACE file ([a717d0a](https://github.com/stencila/stencila/commit/a717d0aa6edd5c3a10d3578ebf5ec1ed7fbd1386))
* **Rust bindings:** Correct casing for property type overrides ([586529a](https://github.com/stencila/stencila/commit/586529a8e91061f337c3f423e55d06e7a2658ead))
* **Rust bindings:** Fix name for Array ([e955f27](https://github.com/stencila/stencila/commit/e955f271c4098132b97496d4df3ca42e872ccc28))
* **Rust bindings:** Use a Box rather than Arc since do not need shared ownership ([fa939cd](https://github.com/stencila/stencila/commit/fa939cd1650c98ee47deb330bccfeeaa6aa54e4d))
* **Rust bindings:** Use Boolean for consistency with schema.org ([c754d33](https://github.com/stencila/stencila/commit/c754d33bb2024a8e508df2730987741c4b0ea570))
* **Rust bindings:** Use pointers to avoid recursive types ([40e27ee](https://github.com/stencila/stencila/commit/40e27eeade71bf6584bc3d8c129c55e2d28ec5c6))
* **Rust parser:** Use `Declare` instead of `Assign` for variable declarations ([ab77d38](https://github.com/stencila/stencila/commit/ab77d3832137e3dd9f35ee3a32f408832d471c63))
* **Rust:** Box optional properties ([be279c0](https://github.com/stencila/stencila/commit/be279c010446a0eacdefb22f2b9c97664075141e))
* **Rust:** Do not box primitive properties; allow overrides ([e817aaa](https://github.com/stencila/stencila/commit/e817aaa2f59d90b5c46a6464cedd7d5ccab8717e))
* **Rust:** Exclude content and parts and add title for simple versions ([62ac660](https://github.com/stencila/stencila/commit/62ac660e58fcd984f3a83d92e568a89788526cf0))
* **Rust:** Expose enum schemas, fix other types ([7c13871](https://github.com/stencila/stencila/commit/7c138713df1f9ed999deb0cedf46822ec06aba8f))
* **Rust:** Fix casing and visibility ([47486cf](https://github.com/stencila/stencila/commit/47486cf7fdbfed61ee51fcd09abdaea206df25c1))
* **Rust:** Fix error message ([a597cf8](https://github.com/stencila/stencila/commit/a597cf81bd7c8c8072985b0ca2b911afbd28d6a7))
* **Rust:** Improve primitive types ([98296aa](https://github.com/stencila/stencila/commit/98296aad9be1cb5b7e32517aee1d7e034ed90848))
* **Rust:** Remove `serde(skip)` for pointer fields ([d18ed5b](https://github.com/stencila/stencila/commit/d18ed5b5d993a7534400dd7b10db2b0f0e203833))
* **Rust:** Reuse property types from base types ([7518b31](https://github.com/stencila/stencila/commit/7518b31e16a88c2f66617f4bc5db4e48cf0daa2c))
* **Rust:** Use String for date value to avoid errors when deserializing partial date strings ([1b892b9](https://github.com/stencila/stencila/commit/1b892b9f26b62e00227950cbef1b1e2cd70c07d1))
* **Rust:** Use strings for digests ([df07e95](https://github.com/stencila/stencila/commit/df07e95ac928f9cb8d6b20c25eb8830416b2d2ca))
* **Schema generation:** Sort children and descendants for more deterministic output ([d04a423](https://github.com/stencila/stencila/commit/d04a4235f424d8d113cdb5c88f41bf3425b88ca9))
* schema-to-typescript.js ([75b7dbe](https://github.com/stencila/stencila/commit/75b7dbe23f2dc66f3229cfd90e3dd9a058d7badd))
* **Schema:** Add CreativeWork to CreativeWorkTypes ([34aa44a](https://github.com/stencila/stencila/commit/34aa44a650097aa19c62261608d9d461a1a7f280))
* **Schema:** Fix missing id and description properties ([5904015](https://github.com/stencila/stencila/commit/590401503f952dadf2e55aab17ba32ca076a2c88))
* **Schema:** For consistency capitalize all enum variants ([c94405d](https://github.com/stencila/stencila/commit/c94405de352f79258e48f44f6fd50e3ce8a450e3))
* **Schema:** Inherit propertyAliases ([a29f215](https://github.com/stencila/stencila/commit/a29f2152c3d2662c9c2417b6cd2ba2c5f347223f)), closes [#126](https://github.com/stencila/stencila/issues/126)
* smal fixes in examples and getting ready for rebase ([c7e2eb1](https://github.com/stencila/stencila/commit/c7e2eb18777a2a0705dbdd018050d46435c08369))
* **SoftwareSession:** make environment optional ([85e05af](https://github.com/stencila/stencila/commit/85e05af38789df8a56ec83c6de9a3f3134ec393d))
* **SoftwareSession:** Refactoring of SoftwareSession and associated types ([eb950f2](https://github.com/stencila/stencila/commit/eb950f210c6d991fd9edf706d18a17f02ade05e0))
* some erros with types and anyOf ([0b10088](https://github.com/stencila/stencila/commit/0b10088486def7f061387c160b362c7a7b23b111))
* some erros with types and anyOf ([dbebc50](https://github.com/stencila/stencila/commit/dbebc50c1bfdc9f192abbdf75e2163e25992cb3d))
* **String:** Rename from Text for better consistency with other data types and languages ([a944fea](https://github.com/stencila/stencila/commit/a944fea47e7da8ea43a3e57b8611709220864c61))
* **Table, Figure, CodeChunk:** Narrow caption to BlockContent falling back to string ([4acc3ba](https://github.com/stencila/stencila/commit/4acc3ba691a17844d7a24f1a295c3d352c83aac6))
* **TableCell, TableRow:** Rename props to `cellType` and `rowType` ([2f9321d](https://github.com/stencila/stencila/commit/2f9321d0a970d6cab05160b46577d6d0b6595ba8))
* **TableCell:** (BREAKING CHANGE) Depracate  property ([c46460c](https://github.com/stencila/stencila/commit/c46460c513b63e3b5b7f2852202fced669ac8201))
* **TableCell:** Fix long description ([ffd7ec5](https://github.com/stencila/stencila/commit/ffd7ec5aec4ea4c373bf8f4a4813a1b34d76b563))
* **TableCell:** fix the id property ([d74d1b9](https://github.com/stencila/stencila/commit/d74d1b9888759abd92231ca357b7e42649514d74))
* **TableCell:** Narrow allowed content to arrays of inline or block content ([a207782](https://github.com/stencila/stencila/commit/a2077829e48749c1f17cc3343366a50f7846b874))
* **TableCell:** Relax content to allow any Node ([f048dbb](https://github.com/stencila/stencila/commit/f048dbb6236d027202ac617314c6e57c0ee8d55e))
* take properties from SoftwareApplication, add some to SoftwarePackage ([d0b6f0e](https://github.com/stencila/stencila/commit/d0b6f0e8e22ef964aa00cc83496185cde14e825b)), closes [#4](https://github.com/stencila/stencila/issues/4)
* **Thing, CreativeWork:** Allow Thing.description and CreativeWork.title to be content (ie. Node[]) ([ad6a002](https://github.com/stencila/stencila/commit/ad6a002a87484ce169e62cdf4930304b5e3270b5))
* **Thing.identifiers:** Apply anyOf to all items in the array ([3e7e81d](https://github.com/stencila/stencila/commit/3e7e81d77a636ed4ee863461e034fb7c998d7ed3))
* **Thing:** IMages property should be an array ([83fe1ba](https://github.com/stencila/stencila/commit/83fe1ba6c5c58bc228311574b8bdcca81de4c9a5))
* throw error in no content in example ([6003947](https://github.com/stencila/stencila/commit/6003947a5b86c3bd381553040bfa0bd97971db06))
* **toJSON:** handle array properties properly ([02dd168](https://github.com/stencila/stencila/commit/02dd16863ba7054ec5a3081078ec25653b617273))
* Treating typed variables as declarations and other as assigns ([dbefd62](https://github.com/stencila/stencila/commit/dbefd625f69e0d253fd04a57a0f2008b3b5d3f21))
* TS generation of function function and type usage in CodeError ([2f43bfa](https://github.com/stencila/stencila/commit/2f43bfa52048de10e445b4a0579316e55daa95ad))
* **TS:** Fix error re. conflicting type definition ([3f227f1](https://github.com/stencila/stencila/commit/3f227f143acf0ef5c8ef4ef417a88efc4cf86861))
* **TS:** Fix Schema generation script ([002b320](https://github.com/stencila/stencila/commit/002b32096fc8bffe26c0209da75e0e4e677550f6))
* **TS:** Fix Typescript definition file path ([07af774](https://github.com/stencila/stencila/commit/07af7748244270da72fb4d0d47ed8023d289652e))
* tweaks to various schemas ([d14f6ba](https://github.com/stencila/stencila/commit/d14f6bac0c6869d117945c0c24077e3739b5f512))
* **Type Guards:** Expose TypeMaps in packaged module ([cdb61e4](https://github.com/stencila/stencila/commit/cdb61e4a897b69a4015a90088655cd60155df91c))
* **Typedoc:** use file mode for doc generation ([1a5615f](https://github.com/stencila/stencila/commit/1a5615f9e977a2c6725061c05db4430f50ea9048))
* **Typescript bindings:** Create a dist/index.js file ([f03c2e1](https://github.com/stencila/stencila/commit/f03c2e18d21cd4bf30d89cbaab18640ff870d34b))
* **TypeScript bindings:** Revert to using any ([4d1b761](https://github.com/stencila/stencila/commit/4d1b761e03bd258d3670f7caa2033cb0fbf90bc7))
* **Typescript guards:** Allow isA to take a possibly undefined node ([2e5dc24](https://github.com/stencila/stencila/commit/2e5dc24d14ce7d7c42885075fc7ee99b15c00621))
* **TypeScript:** Reduce number, and simplify, type guards ([d348d17](https://github.com/stencila/stencila/commit/d348d174be660384369d6fe9887bf82745d1b7aa))
* **Types:** Include Entity in Node union type ([e713276](https://github.com/stencila/stencila/commit/e7132760a9924257336d483a0aa0ac29778cd019))
* typo in Organization and removed logo and owns ([ceb3337](https://github.com/stencila/stencila/commit/ceb33378da010a7e411ed87741f7343fea809974))
* typos ([290692f](https://github.com/stencila/stencila/commit/290692f8ead02ae34ebcbb5f4ad196202708cec8))
* update of build scripts; add environment to document ([e574c3d](https://github.com/stencila/stencila/commit/e574c3d4e66269ec898ecfb1f46ab329bec61f8f))
* Update status properties, add note on status to docs and publish experimental schemas ([7fe6693](https://github.com/stencila/stencila/commit/7fe6693af95980c925c60b793c43e3c3d124a760))
* Updated Python types generation to be more PEP8 compliant ([1e7a6c0](https://github.com/stencila/stencila/commit/1e7a6c0920bfea271af67105189b92449e6adaca))
* updates, mostly for datatable, required for converter ([7306587](https://github.com/stencila/stencila/commit/730658791cab5176066daf48c42252ba6b841292))
* Use allOf where needed ([31be54c](https://github.com/stencila/stencila/commit/31be54c7f40f18561c2374a0ad2ea26743146101))
* use an index.schema.json file for better Typescript generation ([020775f](https://github.com/stencila/stencila/commit/020775fe5dbff4792d0ecc081756dd380408434f))
* use immer to make mutate side-effect free ([3288607](https://github.com/stencila/stencila/commit/328860737261ca1781b175d44631bd2ba09015eb))
* **Validator:** Use a base Validator type ([ed53b4d](https://github.com/stencila/stencila/commit/ed53b4db09d9e8d5269b8445da2daeca767456a3))
* **Variable import and export:** Avoid use of common keywords ([8812e01](https://github.com/stencila/stencila/commit/8812e018dfd0ead25319e5253ec2f40a3bd5f7cd))
* **Various:** Use empty properties object. Ensure $extends. ([c368f9b](https://github.com/stencila/stencila/commit/c368f9b376c6cd39500ca98518660f97d51e977d))
* **VSCode bindings:** Preserve case for easier matching during tests ([c272d28](https://github.com/stencila/stencila/commit/c272d282b58e39a264443359bfd54e1e8629e251))
* **WebSocket:** handle readyState properly ([8b63f34](https://github.com/stencila/stencila/commit/8b63f344753564c57be82585fb575013080d725c))
* **Works:** Put all types derived from CreativeWork in works category ([1b72009](https://github.com/stencila/stencila/commit/1b720096ce7d0b7c9ac617129b2ad911a28d8aa6))


### Code Refactoring

* **Parser keyword:** Rename `codec` keyword to `parser` ([de26e9f](https://github.com/stencila/stencila/commit/de26e9f52dc380155e42211c80c029f1369704d2)), closes [#241](https://github.com/stencila/stencila/issues/241)


### Features

* Add Cite and CiteGroup types ([e222035](https://github.com/stencila/stencila/commit/e22203505c662b6bd809b7f2ac775e6f795a1b61))
* add compile, build and execute functions ([bf3f905](https://github.com/stencila/stencila/commit/bf3f905731dbcd8ebd64ec1da05a8d771b9c4b74))
* add convert function ([359121b](https://github.com/stencila/stencila/commit/359121bc523179c5adcd5a79d9f20c45deef5621))
* add export function and move toJSONLD there ([92d7c37](https://github.com/stencila/stencila/commit/92d7c37129bcc94caec5020c6fb70d67b3a61910))
* Add extends Thing in DefinedTerm schema ([775d0c4](https://github.com/stencila/stencila/commit/775d0c4910c1c92bd206c9d3e952e95b5cd46282))
* Add Figure schema ([b031afb](https://github.com/stencila/stencila/commit/b031afb4d8ce10d11ec6ef2818e08f04c692c859))
* add handle function and stdio server ([338c385](https://github.com/stencila/stencila/commit/338c3851b6cd1b953ce8595b6cf1a9145cec5875))
* add handling of alternative message encodings ([d7e4339](https://github.com/stencila/stencila/commit/d7e4339cb5096ad6730c06bdddc59fa2abe24aaa))
* Add id and meta to Thing ([d3574c3](https://github.com/stencila/stencila/commit/d3574c310110034fd67ba4d2dfe69432cd340b29))
* add import function, closes [#8](https://github.com/stencila/stencila/issues/8) ([1cdf8b3](https://github.com/stencila/stencila/commit/1cdf8b3807b49949ed52a97e649728e68b88fd53))
* add Link ([04560ce](https://github.com/stencila/stencila/commit/04560ce912b8117749308640901d3e89e7fc6bfe))
* add manifest function ([104ac6f](https://github.com/stencila/stencila/commit/104ac6f2b5eea4be08c5a4b923bea03ad106e182))
* add mmap client and server ([725442e](https://github.com/stencila/stencila/commit/725442e4517ee68c67397f63da612662ac623657))
* add more block level nodes; remove Text ([a6a3af9](https://github.com/stencila/stencila/commit/a6a3af9472571d693a4118f5b458a1e0619f9181))
* Add Parameter schema ([cf6e358](https://github.com/stencila/stencila/commit/cf6e3587a98be03fce0a0eb53ac924d5de4a65cd))
* Add Periodical, PublicationIssue and PublicationVolume schema ([4c2e574](https://github.com/stencila/stencila/commit/4c2e574acb01b6461c1fde5c391afc4c5ed0e249))
* Add Python command line executor ([e4dbe3d](https://github.com/stencila/stencila/commit/e4dbe3df64b1082b783dc99b261266230f00c08a))
* Add subjects schema ([de4871e](https://github.com/stencila/stencila/commit/de4871e0373254fba44ace2dd5744d618562a533))
* add TCP client and server ([2251afc](https://github.com/stencila/stencila/commit/2251afc3511681931a314ad6bcd23c19bec08b6f))
* Add type about and genre ([692a9e7](https://github.com/stencila/stencila/commit/692a9e7e7c5a94001cfb3acdd7ac8d52eef397d5))
* add Web Worker client and server classes ([107230d](https://github.com/stencila/stencila/commit/107230d34978ef7871fb52f7e6b2ff487b774756))
* add WebSockets client and server ([a391601](https://github.com/stencila/stencila/commit/a3916011a544ee95966b49b8b0aff8d214fb1065))
* Added 'repeats' and 'extends' properties for Parameter ([398e658](https://github.com/stencila/stencila/commit/398e65823d6496f436a4de40f5fcde5756e7f2dc))
* Added categories for each schema [#102](https://github.com/stencila/stencila/issues/102) ([deffe0d](https://github.com/stencila/stencila/commit/deffe0dacc311c3e6bff05133e4b0baf144a138e))
* Added deregister method ([f4c3bd8](https://github.com/stencila/stencila/commit/f4c3bd87d9941c1e415664fd90371e9676774796))
* Added Entity and made it the base of everything (including Thing) ([a0d89b8](https://github.com/stencila/stencila/commit/a0d89b8e1bc1a601128ee0f04b70fa2c30e63ddb))
* Added first draft of JavaScript executor ([0bdc46e](https://github.com/stencila/stencila/commit/0bdc46e3cd4a59741f430f6481231cadeba7d8f7))
* Added initial CodeChunk schema. ([8b083f8](https://github.com/stencila/stencila/commit/8b083f87db4133d70759acfd59a681b33c59b02f))
* Added listen command for Interpreter ([32d70c9](https://github.com/stencila/stencila/commit/32d70c9970297dbf92f5ccf7f0d9ef38062be581))
* Added Node execution engine/delegator ([7ab2c91](https://github.com/stencila/stencila/commit/7ab2c911c8e4f69f47eac9e866a6596adfd56f3a))
* Added parsing of alters and error capturing ([3e43901](https://github.com/stencila/stencila/commit/3e439010479610d5b506f08c3ca067656db6b10b))
* Added parsing of If, While etc to JS interpreter ([7c062d1](https://github.com/stencila/stencila/commit/7c062d1dec54e2b1aa27d034e65e779bfcc7ea5d))
* Added Software* items ([0189005](https://github.com/stencila/stencila/commit/01890050ca2538833c2dd6e0d0f3411af7725331))
* Added TS/Py interpreter loops ([1898d99](https://github.com/stencila/stencila/commit/1898d99396e666f64ad8832c1a162a3d352f4c37))
* adds HTTP client and server ([8cb8de2](https://github.com/stencila/stencila/commit/8cb8de2ee5c98d5342f6579c6dc30c63d32f3889))
* adds JSON and CBOR message encoders for Javascript ([7670975](https://github.com/stencila/stencila/commit/7670975677dc4506bda7a5c1500f9cb44d35e408))
* **Article:** Add pagination, pageStart, pageEnd properties ([276e0b9](https://github.com/stencila/stencila/commit/276e0b92fdd5b56376288b4bff8b5289e112aaff))
* **CitationTypeEnumeration:** Add an enumeration for CiTO citation types ([dcc3344](https://github.com/stencila/stencila/commit/dcc33442b7429835514250ba1c882835e5c2e973))
* **Cite:** Add content field to Cite schema ([e7826cb](https://github.com/stencila/stencila/commit/e7826cb5ac68eb2deda4ac9e29b3997249b1a41a))
* **Claim:** Draft Claim specification ([43833b4](https://github.com/stencila/stencila/commit/43833b49a9b69f1ead0a13c881aa9f904929222b))
* **Client:** Add event listeners for code execution & kernel restart ([9ff3cb7](https://github.com/stencila/stencila/commit/9ff3cb7aab5db0b6a8d47f89130d8e3308bd5162))
* **CodeChunk:** Add `executeAuto` and `executePure` properties ([16a4bd8](https://github.com/stencila/stencila/commit/16a4bd81d6d11c089cd65c254046f7c2fd7355fc))
* **CodeChunk:** Add more properties to CodeChunk ([49c3543](https://github.com/stencila/stencila/commit/49c3543b21836bf20273888086b54ac297afc68d))
* **CodeChunk:** Add support for caption & label fields ([3d78d9d](https://github.com/stencila/stencila/commit/3d78d9d9740ae1a4a346d474a7144eb524c11a29))
* **CodeExecutable:** Add `DependenciesFailed` variant to `executeRequired` ([3cde344](https://github.com/stencila/stencila/commit/3cde3440600e8d4aacce107a2fa15f9709940826))
* **CodeExecutable:** Add variants to `executeStatus` ([7b01a09](https://github.com/stencila/stencila/commit/7b01a09220701d11b04a3d9fccd4f39801b59367))
* **Comment:** Add comment aspect ([3c06245](https://github.com/stencila/stencila/commit/3c06245eb9ae390650375409de4babf6b833cf6e)), closes [/github.com/stencila/schema/pull/228#discussion_r522498602](https://github.com//github.com/stencila/schema/pull/228/issues/discussion_r522498602)
* **Comment:** Add comment type ([89e93a3](https://github.com/stencila/stencila/commit/89e93a356957ab6146d9d879293231abd49da181)), closes [#227](https://github.com/stencila/stencila/issues/227)
* **Compiled nodes:** Refine types used when compiling a doc ([2da8d60](https://github.com/stencila/stencila/commit/2da8d606dc7da4e807ac6f5306dcf2db278d5063))
* **context:** preliminary [@context](https://github.com/context) from sources ([6982a4d](https://github.com/stencila/stencila/commit/6982a4dd6d53d2d9eb857394f780c7723bece270))
* Converting matplotlib figures to ImageObjects during Py execution ([e080f6b](https://github.com/stencila/stencila/commit/e080f6b3f00703eb746bd2c65caf463d756f1ed8))
* Converting Pandas DataFrames to Datatables in Python JSON output ([39406e5](https://github.com/stencila/stencila/commit/39406e5f72cf4605b5140d5d051968f6661c69c1))
* **CreativeWork:** Add `keywords` property and alias for `references` ([b44a34e](https://github.com/stencila/stencila/commit/b44a34e8e2e072c2178f06ea1ed19e9f0943b1f7))
* **CreativeWork:** Add dateReceived and dateAccepted properties ([788f0bf](https://github.com/stencila/stencila/commit/788f0bf460425f828911efb63b86bb1050d4e7ec))
* **Date:** Add Date schema ([008247f](https://github.com/stencila/stencila/commit/008247f1100a7ed8e111937fd9799f47ebaa54a1))
* **Digests:** Add `buildDigest` and other digests; refactor code types ([0521783](https://github.com/stencila/stencila/commit/05217835bfb45397741c2b25def2c101a012d0ca))
* **Docs:** Generate documentation site from JSON instead of YAML files ([e43ebf1](https://github.com/stencila/stencila/commit/e43ebf1cc22e39e8b9a88b20b870c81b95b7542d))
* **Docs:** Improve property table generation ([8bfdc5d](https://github.com/stencila/stencila/commit/8bfdc5d836ee2b3e1f5a0a87b025ef0ffd83238a))
* **Docs:** Sort properties table by required fields then alphabetically ([d41cadd](https://github.com/stencila/stencila/commit/d41cadd0703667706fe75928e8588dbefde713b1))
* **Docs:** Syntax highlight code blocks in MDX ([40460be](https://github.com/stencila/stencila/commit/40460bec585fd3c5f46f4b2d9386e587b2f18b48))
* **Documents:** Add JSON-RPC methods for obtaining document `kernels` and `symbols` ([9c706d0](https://github.com/stencila/stencila/commit/9c706d0ee2c4358560b04c56d5bd4459f12a0f36))
* **Entity, Thing:** Promote to stable ([234e320](https://github.com/stencila/stencila/commit/234e32009b8319e668688f5dc4336b05282918f0))
* **Executable code nodes:** Add `executeCount` property ([56e0902](https://github.com/stencila/stencila/commit/56e09028389b49813a8c0cd32c837fa883ed4fa3))
* **Executable code nodes:** Add properties for execution status etc ([9e3de92](https://github.com/stencila/stencila/commit/9e3de9270888e0d19a2279cc8d40263566f1cfa3))
* **Executable nodes:** Add properties summarising dependencies and execution ([2cec08b](https://github.com/stencila/stencila/commit/2cec08b3de5b4f63631052a6a5d0b0e2778e9246))
* Extracting features from CodeChunks ([790f9bf](https://github.com/stencila/stencila/commit/790f9bf1d37cef3db3e82c09ebed4ec701a1105e))
* **Factory Functions:** Filter properties if their value is undefined ([64872fa](https://github.com/stencila/stencila/commit/64872fa5f4b26ba1913e82e0791b20fec29585d5))
* Fixes to setup.py ([ee1a6a7](https://github.com/stencila/stencila/commit/ee1a6a71b95cbd8a883a1c31f993a6cb976fd283))
* **Grant & MonetaryGrant:** Add types and properties for representing funding grants ([1c92adf](https://github.com/stencila/stencila/commit/1c92adf6f77329633c6f75831f676dcc0c8cd471))
* **Graph relations:** Add `Declare` relation ([472ccdb](https://github.com/stencila/stencila/commit/472ccdbece22e7156838ee85578cdd6a0ea269f3))
* **HttpClient:** add get and post methods ([f69668b](https://github.com/stencila/stencila/commit/f69668b454513788bd588bf4b82b5f3c7eaba384))
* **Include:** Add sha256 property and add to BlockContent ([3e94190](https://github.com/stencila/stencila/commit/3e941908a7b9e113fc81601fc2ad48e35ef87ec8))
* initial implementation of R package with encoders ([320ef6f](https://github.com/stencila/stencila/commit/320ef6f788dfbd2bd74504b318b8c38f4a0521ab))
* initial version of peer processor connection and discovery ([b6a2659](https://github.com/stencila/stencila/commit/b6a2659df0d13692afe4595423d577ee6ed16d3e))
* initial versions of *.schema.json files and tooling ([eb71029](https://github.com/stencila/stencila/commit/eb710291d09d30d9d6b402cfb4df29e7ecf74379))
* **Js/WIP:** Parsing of CodeChunk properties ([1fdbd1d](https://github.com/stencila/stencila/commit/1fdbd1dd879f852f7fcdbc81c38a060a03bd2399))
* **JS:** Added checking for empty string semaphore in imports ([d2e2d48](https://github.com/stencila/stencila/commit/d2e2d488bf2dea68bbf7e90a2491d857dfe62fb7))
* **Js:** Added Handling of for statements ([e6799f6](https://github.com/stencila/stencila/commit/e6799f61590ff37225eda9e7ae8d5dc2e1990ff4))
* **JS:** Added parsing of try/except ([81942ec](https://github.com/stencila/stencila/commit/81942ece0901e9672f2ca3f9462b5683a2998196))
* **Js:** Adding timing of CodeChunk execution ([b1aa9cc](https://github.com/stencila/stencila/commit/b1aa9cce778a9f66347c3135fb67bfcc8a48c575))
* **Js:** Capturing files read by readFile/readFileSync and open ([aaf3fa4](https://github.com/stencila/stencila/commit/aaf3fa480cf75945128b01fd92da24c3392f7df7))
* **Js:** Catching exceptions during parsing/execution ([e499eb4](https://github.com/stencila/stencila/commit/e499eb4b343596a4ad6316621532aae557a10905))
* **JS:** Interpreter now requires command ([d9d275f](https://github.com/stencila/stencila/commit/d9d275f334b61b3ee9051d210997e29081410b3c))
* **JSON Schema:** Allow for inline $refs ([e426380](https://github.com/stencila/stencila/commit/e4263805c3725c12eb8a8532fc57dbc90c8bc864))
* **JSON Schema:** Generate union type for descendant types ([3376d73](https://github.com/stencila/stencila/commit/3376d7351f296f7ed1a4d1bfe0562bec247c6a7d))
* **Kernels:** Allow restarting one, or all, of the kernels in a `KernelSpace` ([be02620](https://github.com/stencila/stencila/commit/be0262001dcc766379eed7b3efbaf826e595bba2))
* **ListItem:** Add item and position properties ([2da1545](https://github.com/stencila/stencila/commit/2da15458968b5633d37e609d8ce97ecd7f0be24a)), closes [/github.com/stencila/encoda/blob/9190db9fbc77510c73359b4a53fca9b1977e23a0/src/codecs/html/index.ts#L1606](https://github.com//github.com/stencila/encoda/blob/9190db9fbc77510c73359b4a53fca9b1977e23a0/src/codecs/html/index.ts/issues/L1606)
* **ListItem:** Add ListItem schema ([7f78868](https://github.com/stencila/stencila/commit/7f788688e1d76ea4dc869851347097dd7b85b62c))
* **Math:** Add Math, MathFragment and MathBlock nodes ([74f4b55](https://github.com/stencila/stencila/commit/74f4b55084042eb63dac0827514b6fffbc5d5e94))
* **MathBlock:** Add label property ([d1b850d](https://github.com/stencila/stencila/commit/d1b850d5ce6ecbf7fa50a3d53da77ea5833bf0cd)), closes [#246](https://github.com/stencila/stencila/issues/246)
* **Microdata:** Add higher level HTML Microdata functions ([67b850e](https://github.com/stencila/stencila/commit/67b850edd0493f60167e170cfabf8df24617f226))
* **Microdata:** Add microdataRoot function ([a9b1989](https://github.com/stencila/stencila/commit/a9b1989ac07767dc90b091fa6b95ce92d9ac8a3d)), closes [#175](https://github.com/stencila/stencila/issues/175)
* **Microdata:** Consider `role` when generating itemprop ([65c3772](https://github.com/stencila/stencila/commit/65c37722db3043c9d381cd0588bd147c519c004f))
* **NontextualAnnotation:** Adds node type for text that has a non-textual annotation ([9b593eb](https://github.com/stencila/stencila/commit/9b593eb31aeabe397734d08c802591bc13322380)), closes [#211](https://github.com/stencila/stencila/issues/211)
* **Note:** Draft Note specification ([b187519](https://github.com/stencila/stencila/commit/b187519d72ed8d77fa85bc3c44abc1b81ad5d93a))
* **Organization:** Add logo property ([f03d04c](https://github.com/stencila/stencila/commit/f03d04c19f1493b23982cefed5199c47521fc31c))
* **Organization:** Add members field ([f5883dc](https://github.com/stencila/stencila/commit/f5883dc19c686a867bf1b7efae621990eddbdb7b))
* **Parameter:** Add schema schemas ([d5b67b0](https://github.com/stencila/stencila/commit/d5b67b0a9d9c21e72dacafd7c64dae849a128cc6))
* **Parameter:** Add to InlineContent ([74235e1](https://github.com/stencila/stencila/commit/74235e19bb11eb0b3748f2c612a4f83020834fae))
* **Person:** Add example to Person schema ([2e17892](https://github.com/stencila/stencila/commit/2e178928c0fa3e760309de4053ad34e505488e0b))
* **PostalAddress:** Add post address schema type ([8a0de66](https://github.com/stencila/stencila/commit/8a0de6645fef7d0c60225034cca0a44f13d2f275)), closes [/github.com/stencila/encoda/issues/458#issuecomment-593746231](https://github.com//github.com/stencila/encoda/issues/458/issues/issuecomment-593746231)
* **Primitive types:** Add schemas for primitive types ([e402847](https://github.com/stencila/stencila/commit/e4028479abea3fb86243559b709b53f5fe81f378)), closes [/github.com/stencila/encoda/blob/356b8e08f71880f12236bac7b0bcb2c272f4f60b/src/codecs/html/microdata.ts#L148](https://github.com//github.com/stencila/encoda/blob/356b8e08f71880f12236bac7b0bcb2c272f4f60b/src/codecs/html/microdata.ts/issues/L148)
* Promote several types from experimental ([c5941e5](https://github.com/stencila/stencila/commit/c5941e55bd15c197b1dd752014e6fff2e35895da))
* **PropertyValue, Thing.identifers:** Add ([00ec60f](https://github.com/stencila/stencila/commit/00ec60faa9227c537bf01a7d44464ee427299b9d))
* **Py:** 'compile' arg and MPL figure fixes ([5b791d5](https://github.com/stencila/stencila/commit/5b791d5df440e5282cbf2e01f3169c8d501c331c))
* **Py:** Added checking for empty string semaphore in imports ([648ac8e](https://github.com/stencila/stencila/commit/648ac8e73afaf0b82c2997e93de076219fb562d8))
* **Py:** Added Exception parsing ([5e55bcb](https://github.com/stencila/stencila/commit/5e55bcbfd4c36356f1612b5a4ff59bad37e08137))
* **Py:** Added Python args/kwargs parsing ([2f4b927](https://github.com/stencila/stencila/commit/2f4b9271f54fc780a26ff9295f317810ec670722))
* **Python and R bindings:** Initial versions of bindings for Python and R ([8266cf7](https://github.com/stencila/stencila/commit/8266cf7fc707fa6fd6f1093a35549a8880ae438f))
* **Python bindings:** Add node_type utility function ([e4a448a](https://github.com/stencila/stencila/commit/e4a448a4ee3d6af848ce8b26a4604550c66bf923))
* **Python bindings:** Add utilty functions for converting to/from JSON ([b4c8aa4](https://github.com/stencila/stencila/commit/b4c8aa4a7f005621b7de5f14fcffda58bde75f01))
* **Python:** add initial Client and Server implementations ([312e1bc](https://github.com/stencila/stencila/commit/312e1bc2131bc16637636b2dba21d1d068e5a461))
* **R:** Add compilation of CodeChunks ([68a183e](https://github.com/stencila/stencila/commit/68a183eaa9610b4307fe2f40fc4a8f5a2c5aef62))
* **R:** Add JSON and data.frame conversion functions ([8d1176b](https://github.com/stencila/stencila/commit/8d1176bc3638813c51d1ce0f27d08bedc2ac4e73))
* **R:** Conversion between Datatable and data.frame ([e34786d](https://github.com/stencila/stencila/commit/e34786dd0c9426f65e5ab62856d61d95fd1bca04))
* **Review:** Add review type ([0779830](https://github.com/stencila/stencila/commit/077983073b30f92769a0793063d9a56cb0dd5720)), closes [#227](https://github.com/stencila/stencila/issues/227)
* **Rust bindings:** Add  JSON serialization and deserialization ([7bee60f](https://github.com/stencila/stencila/commit/7bee60f515a5a2280fc92d9ef93cf98bb6f9f868))
* **Rust bindings:** Add bindings for Rust ([34d789f](https://github.com/stencila/stencila/commit/34d789f0b171c9383e6b59b0d956629209c3bb13))
* **Rust bindings:** Add type name and id traits ([43c0554](https://github.com/stencila/stencila/commit/43c05549f8a69f5308708de4ea6189d430d5d984))
* **Rust:** Add `Cord` for use in digest, and other, properties ([bcc186d](https://github.com/stencila/stencila/commit/bcc186d9e56a3563a2831824b090496d6930cfea))
* **Rust:** Add Clone derive ([5f1cfb5](https://github.com/stencila/stencila/commit/5f1cfb5650902d4ab909191036f27e0e85a334bc))
* **Rust:** Add convieience functions for `Date` type ([3d6e89d](https://github.com/stencila/stencila/commit/3d6e89d9eccf134e05e9207b7beda773d377c4c5))
* **Rust:** Add trait for type name and id ([fd6f0a3](https://github.com/stencila/stencila/commit/fd6f0a37dde54d5363b7854aae9be6b4ebcfbfd6))
* **Rust:** Include map of schemas in crate ([4b82b26](https://github.com/stencila/stencila/commit/4b82b26e406850d73f964ed74acdd04ddba156dd))
* **Rust:** Remove `NodeTrait`; `Null` as struct ([976c2af](https://github.com/stencila/stencila/commit/976c2af0812ddb497e92c7e98715a0adbd554689))
* **Rust:** Use `strum` to provide a string representation of enum variants ([1b7060a](https://github.com/stencila/stencila/commit/1b7060ab8fd88600f08dd67e2ca2729ac8375607))
* **Schema:** Rename property format to mediaType ([bfb10d6](https://github.com/stencila/stencila/commit/bfb10d6cc89204fb0b6c3aa413ea867c51d95617))
* **Server:** add error details ([545867a](https://github.com/stencila/stencila/commit/545867a68acae0ecdb3a2033449cf76045e4ae0b))
* Simplify schema for CodeChunk ([4d6b378](https://github.com/stencila/stencila/commit/4d6b378a7149ff203eda2c391716831f22052a97))
* **SoftwareSession et al:** Promote to status unstable ([74da849](https://github.com/stencila/stencila/commit/74da849e7772649642be465f1b9e4e963e3d321d))
* **SoftwareSession:** Add properties and rename others ([b7f30de](https://github.com/stencila/stencila/commit/b7f30de68f5227d86aed2a891212c4508baf7ffc))
* **Superscript, Subscript:** Add types for super- and sub-script nodes ([0d4f131](https://github.com/stencila/stencila/commit/0d4f131a8ce0c1d131a72b661f1dd4da38616286))
* **Table:** Add properties to indicate header cells ([129f722](https://github.com/stencila/stencila/commit/129f72244746e639298f0bfb2747eb29a7299736))
* **TableCell:** Change content to array of BlockContent ([c71681c](https://github.com/stencila/stencila/commit/c71681c349553dff927536ceefb55dea1562f13c)), closes [#136](https://github.com/stencila/stencila/issues/136)
* **Thing:** Add images property ([45eeba0](https://github.com/stencila/stencila/commit/45eeba0bb94cb00c14a89e5d2e0f789d744ed35c))
* **Type Guards:** Add isInstanceOf guard for matching descendant types ([9985936](https://github.com/stencila/stencila/commit/9985936cdd588c30c4ae856f24b019ba6262db56)), closes [#135](https://github.com/stencila/stencila/issues/135)
* **Type Guards:** Allow typeGuards to work on undefined nodes ([35a9ba7](https://github.com/stencila/stencila/commit/35a9ba72c84a87b4cc7294b9dacb5e19f08faabd))
* **TypeGuards:** Port type guards from Encoda to Schema project ([cb0c050](https://github.com/stencila/stencila/commit/cb0c050161412b732a36023acbfc4385e19e12a0))
* **Typescript factory functions:** Only first required prop is unnamed ([02b3483](https://github.com/stencila/stencila/commit/02b34831cb2634fab63a91a8ec86fbd11a3efc78))
* **Typescript:** Add a more convienient single-type type guard ([0e59220](https://github.com/stencila/stencila/commit/0e59220598d3c047daef59a2f53e84f31b7cb8bd))
* **Typescript:** Add isType type guard ([ed8fb4a](https://github.com/stencila/stencila/commit/ed8fb4af76eab15ba9d737a729d066e2c0b73fde))
* **Typescript:** Adds factory functions for Typescript ([39d0fc6](https://github.com/stencila/stencila/commit/39d0fc62a757c6d1e3caacfc6d3cbaa7eae850b9)), closes [#84](https://github.com/stencila/stencila/issues/84)
* **UnixSocketClient/Server.py:** add Python Unix domain socket client/server ([d15a45c](https://github.com/stencila/stencila/commit/d15a45cb049709c2964d5ef72fd21a9776cd2d26))
* **Util:** Add markTypes TypeMap ([1552d06](https://github.com/stencila/stencila/commit/1552d0683e72934c8f0bb2ac6ff321c321041f89))
* **Util:** Add Typescript utility functions for inspecting JSON Schemas at runtime ([d5475f9](https://github.com/stencila/stencila/commit/d5475f9407b75b5f9b3f8447e3d8a9fee085f492))
* **Util:** Add version and URL utility functions ([274dd52](https://github.com/stencila/stencila/commit/274dd52e0a7361517e28d17f335c1ed5cab7b6a6))
* **VSCode bindings:** Add maapings between file types and schemas ([2544b6e](https://github.com/stencila/stencila/commit/2544b6ea755239cef67cbaaf236a92ebcce1f6c6))


### Performance Improvements

* **Rust:** Do not include meta property ([893de26](https://github.com/stencila/stencila/commit/893de2697a9a505783312d09dd7f4d1a62af470e))
* **Rust:** Reduce memory footprint of type deserialization discriminant ([7c36200](https://github.com/stencila/stencila/commit/7c3620054089918ea9ad0b2c2dbdd643a30c7487))
* **Rust:** Use simple structs for creative works when present as inline or block content ([9a650d1](https://github.com/stencila/stencila/commit/9a650d13206c0f8d0abba7b0995cebabbc606b0a))


### Reverts

* Revert "ci(R): Switch to R 3.6" ([d2c5724](https://github.com/stencila/stencila/commit/d2c57242df1333fb28fa39ccc6d6cdb70cb154bc))


### BREAKING CHANGES

* **Parser keyword:** Renaming of `codec` keyword to `parser` will break existing validation / coercion.

# [0.142.0](https://github.com/stencila/stencila/compare/v0.141.0...v0.142.0) (2022-01-24)


### Bug Fixes

* **Execution cancellation:** Improve handling of cancel requests ([116329b](https://github.com/stencila/stencila/commit/116329be20fee5284a70489b6e24c041fa41d4d9))
* **Kernel spaces:** Abort monitoring task when dropped; ensure `new` called from `documents` module to start ([b9b136e](https://github.com/stencila/stencila/commit/b9b136ed00d07ab5c577f8047538c93d4d5a72e3))
* **Node execution:** Ensure that on-forked tasks are in their own stage ([81ac7a0](https://github.com/stencila/stencila/commit/81ac7a02f230b711fb4dbba6a50bca847bfc3414))
* **Node execution:** Handle cancelling of node properly ([8516ce1](https://github.com/stencila/stencila/commit/8516ce14e8ba0188b6369c8f0fe2fd98ede52498))


### Features

* **Dependency graphs:** Add `require` relation to moe succinctly, less hackily express dependency between code nodes ([33384d5](https://github.com/stencila/stencila/commit/33384d598e96c7301a3f674abd50fbd7ca3f0ced))
* **Documents:** Add `restart` method for replacing `KernelSpace` ([712b98f](https://github.com/stencila/stencila/commit/712b98fac04be557d6f7814b1cb055fd52d99aea))
* **HTML encoding:** Add document toolbar ([e76e1ed](https://github.com/stencila/stencila/commit/e76e1eda4e0d8d6abe9086513505b766e28cf56d))
* **Node execution:** Cancel execution tasks where possible ([843861e](https://github.com/stencila/stencila/commit/843861e6cebbfd577c21076be791e51d7f1b76c3))

# [0.141.0](https://github.com/stencila/stencila/compare/v0.140.0...v0.141.0) (2022-01-24)


### Bug Fixes

* **Dependencies:** Upgrade to `stencila-schema` 1.16.1 with fixed regex for media types ([f81f78f](https://github.com/stencila/stencila/commit/f81f78fb31169f38ffe9feda2ac87d872f14a4b5))
* **IPYNB codec:** Change `root_types` to `Article` only ([eb5e88f](https://github.com/stencila/stencila/commit/eb5e88f0458d9554f39aa62d4be75d7ce995ebca))
* **Node coerce:** Handle unrecognised escape sequence in schema regex patterns ([8a809e0](https://github.com/stencila/stencila/commit/8a809e050e60fe5aa675b2751d1e1af39f8fc643))
* **Pandoc codec:** Strip any `file://` prefix from the URL of media objects ([eb77b44](https://github.com/stencila/stencila/commit/eb77b44c68b349cb3508fc5a34aa8e7d856cb58d))
* **Patches:** Include `media_type` property when diffing `MediaObject` nodes ([c4312ac](https://github.com/stencila/stencila/commit/c4312accfd3da4e0e40c1313237330439204f2a5))
* **PNG codec:** Abort handler task before dropping browser ([286640f](https://github.com/stencila/stencila/commit/286640fce435f3729dc90399c098f3f2806cec8c))


### Features

* **Codecs CLI:** Generate a Markdown table for `list` command ([50f203f](https://github.com/stencila/stencila/commit/50f203f3d0cba4516a690a705896b404f636de58))
* **Codecs:** Integrate all codecs into application ([92f7ca5](https://github.com/stencila/stencila/commit/92f7ca5f6759a141b17798bed4ac3d128804f87d))
* **Person codec:** Implement `to_string` ([b4a0edf](https://github.com/stencila/stencila/commit/b4a0edfa9f9ce9aae136a2074cfd09ba2a4eb78b))


### Performance Improvements

* **Codecs:** Use async read/write ([445492b](https://github.com/stencila/stencila/commit/445492bc1982a3c8d793e73481e849db63a5afbe))

# [0.140.0](https://github.com/stencila/stencila/compare/v0.139.0...v0.140.0) (2022-01-19)


### Bug Fixes

* **Dependencies:** Upgrade to `@stencila/components` 0.49.0 ([9df5777](https://github.com/stencila/stencila/commit/9df57773a4b383400f93418e46a18700e2a0fd41))
* **Documents:** Add response receivers to enable waiting for `patch`, `compile` and `execute` ([96b0d4e](https://github.com/stencila/stencila/commit/96b0d4eb0033f5958e20202caa47f3357b9407f8))
* **Execution plan:** Do not exclude nodes with `start` as a dependency ([7b6089b](https://github.com/stencila/stencila/commit/7b6089bf93ffbbbda8cc9fac512c2a3b49011dbb))
* **Execution plan:** Remove unessary # prefix for id ([640911a](https://github.com/stencila/stencila/commit/640911a4322fb129cc83bec688fe11ca6030438f))
* **HTML encoding:** Nest code dependency elements within own `div` for compatability with patching ([ef2be8c](https://github.com/stencila/stencila/commit/ef2be8cf8426eb18ffcd74f8cd7fceb42deb0a67))
* **HTML encoding:** Refinement to encoding of code dependencies ([09503c8](https://github.com/stencila/stencila/commit/09503c8f4bd4c708f6b8edcecdfe93d02e9bd03b))
* **HTML encoding:** Use <span> for `CodeExpression` dependencies ([f61545c](https://github.com/stencila/stencila/commit/f61545c9058ec3e54256b059bf612a5e32dc4522))
* **Kernels:** Select `store` kernel is specifically selected ([85048a0](https://github.com/stencila/stencila/commit/85048a0521a268f5e0086dd2d03399ed29a3d318))
* **Node execution:** Improve assessment of which nodes to include in execution plan ([9a71570](https://github.com/stencila/stencila/commit/9a715706886345071792aba6f4cfac4bc86f9c65))
* **Node execution:** Request a full compile after each node is executed ([dcf39e9](https://github.com/stencila/stencila/commit/dcf39e9dde774414b544e8506f3efcbb64ffdcc2))
* **Node patches:** Include `id` when diffing and patching code nodes ([5159968](https://github.com/stencila/stencila/commit/5159968a7dc04338cf88ad49dfc5fa9b9ffe5b95))
* **Python microkernel:** Fix issue availability of imports in functions ([3b0d442](https://github.com/stencila/stencila/commit/3b0d44285be4c3fb4e10de8d7647bf90d64ed8c0))
* **Web patches:** Handle extraneous comments in Web Components ([9b65da8](https://github.com/stencila/stencila/commit/9b65da8dff782d8e00b4d99c90743ed49b6380f5))
* **Wilmore:** Only style Link schema nodes ([bbcb998](https://github.com/stencila/stencila/commit/bbcb998261d1958c80fdeed714311675deff0b9d))


### Features

* **Documents:** Add `start` argument for `run` command ([317b48d](https://github.com/stencila/stencila/commit/317b48dcddf25ca45f0e224452d6556dd61086c9))


### Performance Improvements

* **Web:** Don't wait for components before populating kernels ([18101f1](https://github.com/stencila/stencila/commit/18101f130c953443192e9093b140c870bf017063))

# [0.139.0](https://github.com/stencila/stencila/compare/v0.138.0...v0.139.0) (2022-01-17)


### Bug Fixes

* **Bash kernel:** Escape percent signs ([180c3ea](https://github.com/stencila/stencila/commit/180c3eae6ff17420842a7d647f6fadd70ac6ddfc))
* **Bash parser:** Handle tags in comments ([b2c6a2c](https://github.com/stencila/stencila/commit/b2c6a2c02ef37973db01dece5ed8d09996d7c152))
* **Calc kernel:** Convert more types of nodes to numbers ([9736d67](https://github.com/stencila/stencila/commit/9736d670779e1128e037042f8d7f5c4bb446d29d))
* **Calc kernel:** Handle conversion of strings to numbers ([0eb8aa1](https://github.com/stencila/stencila/commit/0eb8aa1469d904755eb8d2bcbbc94d072756eb99))
* **Calc parser:** More robust handling for regex groups ([6df16e6](https://github.com/stencila/stencila/commit/6df16e6513ddac93bdf2c5054487867c81f98909))
* **Code analysis:** Fix population of dependents and sorting ([1838737](https://github.com/stencila/stencila/commit/18387379a482c9bdd4238b1e22a211a74137aee1))
* **Code dependencies:** Order by appearance in document ([9853c2d](https://github.com/stencila/stencila/commit/9853c2dc45cc810d3c6a05db7c8b699c62c16d0b))
* **Code dependencies:** Remove invalid variant for `CodeExpression` ([09fe667](https://github.com/stencila/stencila/commit/09fe667abe926887278d1a45975cb10b1854c08d))
* **dependencies:** update dependency @stencila/components to v0.48.0 ([c163e69](https://github.com/stencila/stencila/commit/c163e695031bc4bf3b2716f992108a81e47400da))
* **Dependencies:** Upgrade to `async-trait` 0.1.52 ([d4f5ebb](https://github.com/stencila/stencila/commit/d4f5ebbaabaa87e92075e124b84b93c4e2284d2e))
* **Dependencies:** Upgrade to `once_cell` 1.9.0 ([85daa8e](https://github.com/stencila/stencila/commit/85daa8e0e503f00e52840696cc302881602df6b9))
* **Dependencies:** Upgrade to `pulldown-cmark` 0.9.0 ([f0119e7](https://github.com/stencila/stencila/commit/f0119e793f5d6e32138cc79708c5ab689fad8e79))
* **Dependencies:** Upgrade to `reqwest` 0.11.9 ([14b1612](https://github.com/stencila/stencila/commit/14b161250ad8c0ada8e9ea37f505172d288bc8b7))
* **Dependencies:** Upgrade to `serde_json` 1.0.75 ([a481dab](https://github.com/stencila/stencila/commit/a481dabad470901f61ffdae067b4871154d20097))
* **Dependencies:** Upgrade to `serde_yaml` 0.8.23 ([ceee49f](https://github.com/stencila/stencila/commit/ceee49f77c1030262939c92a273aa958d30ba10f))
* **Dependencies:** Upgrade to `stencila-schema` 1.16.0 ([05a6b8e](https://github.com/stencila/stencila/commit/05a6b8efcef57ac5878af7f18523f26d37e3aaa6))
* **Dependencies:** Upgrade to `tracing-subscriber` 0.3.6 ([ee17f32](https://github.com/stencila/stencila/commit/ee17f321c79ca3c0f96423449da0f237b67b2e2a))
* **Dependencies:** Upgrade to Stencila schema 1.15.0 ([b053a88](https://github.com/stencila/stencila/commit/b053a88f8037603cb4cc13a878b1aadaa551cfc2))
* **Deps:** Upgrade to schema 1.14.0 ([fdcbb52](https://github.com/stencila/stencila/commit/fdcbb52ca0dd2201f7a4e7e0df1fb65ca7cdf7be))
* **Documents:** Fix initial reading of document to ensure compile before render ([f43f503](https://github.com/stencila/stencila/commit/f43f5034d6b88455bccc9ba1fc51d362d5646467))
* **Execution plans:** Consider `autorun` when generating plans ([2b47db0](https://github.com/stencila/stencila/commit/2b47db07341b08f2fa58ba3548e682fbaea230f9))
* **Execution plans:** Fix application of maximum concurrency ([70446ea](https://github.com/stencila/stencila/commit/70446ea044514ca92fc5fea50468fcd64d87a89e))
* **Execution plans:** Ignore `content_digest` when determining `is_stale` ([d9d4e10](https://github.com/stencila/stencila/commit/d9d4e1015c0e1eed821fc45922b9398225e7d64a))
* **HTML encoding:** Encode `executeAuto` property of dependencies and dependents ([934a871](https://github.com/stencila/stencila/commit/934a871647fd4d993f26b7a63acd41fd01a6d5a5))
* **HTML encoding:** Return `String` ([305a672](https://github.com/stencila/stencila/commit/305a67292d5ff74c0e728495158745d999802e31))
* **HTML encoding:** Use `<span>` instead of `<pre>` for text outputs ([656bea1](https://github.com/stencila/stencila/commit/656bea13fe2560cdb403d37ab4870a38f0d35fee))
* **HTML encoding:** Use existing attribute names when encoding attributes for code dependencies ([4cef1a0](https://github.com/stencila/stencila/commit/4cef1a0ce6e5a09ca25b03cbf29bb1ffe8cdd6ba))
* **IPYNB encoding:** Add required `execution_count` property ([5831741](https://github.com/stencila/stencila/commit/583174109da78d3720fc6451e33cea5443498164))
* **Jupyter kernels:** Upgrade `sha2` and `hmac` dependencies ([2df071a](https://github.com/stencila/stencila/commit/2df071a02701bb7879b1b0b79b943fcefeaff362))
* **Kernel:** Make `is_forkable` default to returning value from spec ([d17871f](https://github.com/stencila/stencila/commit/d17871fb5f851ce8e480e53609dba0fbfa9510df))
* **Kernels:** Return a task with error when unable to dispatch ([14ed433](https://github.com/stencila/stencila/commit/14ed433199032ce42fce2ccb5b695e40b235384e))
* **Node dependencies:** Do partial recompile after execution ([ff61de6](https://github.com/stencila/stencila/commit/ff61de6df6029b390d4388d8dcb1db4f67f2735a))
* **Node execution:** Fix assesment of early stopping of stages ([80b9c28](https://github.com/stencila/stencila/commit/80b9c283cc96dc5a00d9d858fbcc0563d264df23))
* **Node execution:** Include `DependenciesFailed` variant in `execute_required` property ([76bbb40](https://github.com/stencila/stencila/commit/76bbb409950ed60d9d41feb6207708c30a6fca97))
* **Node execution:** Update execute status of nodes and stop if any dependencies have not suceeded ([48d048d](https://github.com/stencila/stencila/commit/48d048d3816dcd4881c0ba0ae5d5794e64f4ad07))
* **Node execution:** Use new immmutable pointer and alter API for better performance ([ec12738](https://github.com/stencila/stencila/commit/ec127383a67754ea3dda731af93cb813ef1a84b2))
* **Parsers:** Treat module imports as side effect causing ([31bf256](https://github.com/stencila/stencila/commit/31bf256b7cec17899331d5ed1ee094cde020aae2))
* **Rust parser:** Handle tags in comments ([9430e5e](https://github.com/stencila/stencila/commit/9430e5ef7e233371710974823b206ac58024aaae))
* **Rust:** Upgrade various dependencies ([aef793e](https://github.com/stencila/stencila/commit/aef793ef434a27d6713931c88f5578f95e871f6d))
* **Tree-sitter parsers:** Strip carriage returns to avoid different digests on Windows ([957ce8b](https://github.com/stencila/stencila/commit/957ce8bb203359b01178b7b52839caa5052fd264))


### Features

* **Calc kernel:** Add `now` function ([6c3c713](https://github.com/stencila/stencila/commit/6c3c7133b18aebbd50c81abc2d774500e6fc0d37))
* **Code dependencies and dependents:** Enable patching and encode to HTML ([3e81984](https://github.com/stencila/stencila/commit/3e81984ec03d3655b72f5c718fe6b7474777512d))
* **Document parameters:** Execute after patch of parameter value ([09a3ecc](https://github.com/stencila/stencila/commit/09a3eccafd382940a2455ce6ef664c56d146ad30))
* **Documents:** Add `run` CLI command (includes display of execution plan) ([9d525e4](https://github.com/stencila/stencila/commit/9d525e4b6439d5ff61a049b3d0c8af4beb653f9f))
* **Execution plans:** Add `autorun` property to `ResourceInfo` and corresponding comment tag ([63c24df](https://github.com/stencila/stencila/commit/63c24dfc3a49dfd95e84dedfa26d3ae50090de93))
* **Node patches:** Add `mutate` function for convienient patch generation ([011fbbf](https://github.com/stencila/stencila/commit/011fbbf21fc6db185b738055d14893c24cb326ea))
* **Node patches:** Add `produce` function ([c643e86](https://github.com/stencila/stencila/commit/c643e86e7e6577452ff7718f3f808e21cb773ff9))
* **Patches:** Combine several patches into one ([f898e7b](https://github.com/stencila/stencila/commit/f898e7bb2152b072312b166dee258597a8e3336c))
* **Tree-sitter parsers:** Generate a semantic digest of the parsed concrete syntax tree ([6577997](https://github.com/stencila/stencila/commit/65779972acae606c5cba4e84f0a749e233981ab2))


### Performance Improvements

* **Binary crate:** Cache `$PATH` directories and reduce `debug!` logs ([5e6cc18](https://github.com/stencila/stencila/commit/5e6cc18ad4ad58953356317e00a754c61d8b3308))

# [0.138.0](https://github.com/stencila/stencila/compare/v0.137.1...v0.138.0) (2022-01-10)


### Bug Fixes

* **Binary crate:** Re-add dep and fixup feature flags ([b4b6961](https://github.com/stencila/stencila/commit/b4b6961d34dc67dccf56ff52fad19fc49cd5886b))
* **Calc kernel:** Handle conversion of integers ([5a704f0](https://github.com/stencila/stencila/commit/5a704f020b865f168b888899b2108b37586c2d11))
* **CLI:** Allow `display` option to override custom display format ([00cb4e2](https://github.com/stencila/stencila/commit/00cb4e27262bc963ccfaf76dd617681c16e14dc7))
* **Codec:** Use `create` instead of `open` when encoding to a path ([03c7eb1](https://github.com/stencila/stencila/commit/03c7eb1f54deea4bdbdffa1fc72e40c3d04ff8b9))
* **Dependency graph:** Only use content digest is semantic digest is empty ([5e054ff](https://github.com/stencila/stencila/commit/5e054fff1ba2b21da98370fe5f2211f8e36ec75b))
* **Dependency graphs:** Ensure resources with no relations are added to the graph ([b9c9c1a](https://github.com/stencila/stencila/commit/b9c9c1ae8e4d0787860c4e47cb0d1ecc066381be))
* **Formats:** Add variants for `Date` and `Person` text representations ([1a6f0fe](https://github.com/stencila/stencila/commit/1a6f0fecd9efbb713313c5a14c75a0a7bf77066e))
* **Graph resources:** Use forward slashes for `File` resources for consistency across platforms ([b25ddf4](https://github.com/stencila/stencila/commit/b25ddf4c54ba5eb639a342d934c6b9d6d703d03f))
* **Graph resources:** Use forward slashes for other resources too ([744e1c0](https://github.com/stencila/stencila/commit/744e1c061846d6ab2337400a19ec5e512b1df2ca))
* **Graphs:** Place line number in parentheses for GraphViz format ([084c531](https://github.com/stencila/stencila/commit/084c5316ba3091d5b610100e1f5f3c6a40e7f0c1))
* **Kernels:** Do not include newlines in code of task table ([3c6a193](https://github.com/stencila/stencila/commit/3c6a193bac4de559f77a71171bbea7e7ba07699e))
* **Kernels:** Improve kernel selection and make `back` and `fork` normal options ([4aa378f](https://github.com/stencila/stencila/commit/4aa378f9a383e9fc9d0d2a6b6ca9698a34c3e8d9))
* **Kernels:** Remove unecessary `is_async` argument ([43f52d6](https://github.com/stencila/stencila/commit/43f52d6a2f06d73676f01e446c4ca48a87e2cb74))
* **Microkernels:** Execute asynchronously even if kernel is not interruptable ([0a0e4b4](https://github.com/stencila/stencila/commit/0a0e4b4080564d1138d84b37823b7fcb550c50f1))
* **Node bindings:** Correct module name ([fec9925](https://github.com/stencila/stencila/commit/fec9925598a0ccd4531c0fba1f9315eb937a6cd6))
* **Node bindings:** Fix access to project graph ([3c5f8ce](https://github.com/stencila/stencila/commit/3c5f8ce3d2647408e572f0ad2976d061d0985425))
* **Node compilation:** Keep track of the last programming language of code nodes ([e695719](https://github.com/stencila/stencila/commit/e6957197986b7dd60caa4691e6812b8f410e14fd))
* **Node compilation:** Use shorter, more semantic but still unique (to document) node ids ([2083cad](https://github.com/stencila/stencila/commit/2083cad0644ae8236456560fc31317c2db0f9017))
* **Node patches:** Only replace atomics if not equal ([a5ee690](https://github.com/stencila/stencila/commit/a5ee69021bc3e8e255ec5eb257db93fc2fb37d3d))
* **Node patches:** Replace atomic node types with node types ([b83b537](https://github.com/stencila/stencila/commit/b83b537239ee8a3751697e5bd682fc4ba6cfcfc2))
* **Pandoc codec:** Updates for changes in `formats` and `binaries` ([079ca14](https://github.com/stencila/stencila/commit/079ca145643907d9dfb9c71caa72451591e8577e))
* **Parser:** Add `[@alters](https://github.com/alters)` tag ([c94129a](https://github.com/stencila/stencila/commit/c94129a43a3adebad21244b1bdc6860f7f7d7e09))
* **Parsers:** Fix regex to detect tags with no arguments e.g. `[@pure](https://github.com/pure)` ([4f8aa9e](https://github.com/stencila/stencila/commit/4f8aa9e51135b4c9a1715988b3af8be9a1f8cd9e))
* **Parsers:** Pass on other parse info ([b4e6988](https://github.com/stencila/stencila/commit/b4e698882b4a6e53179671e0408f389c310976b8))
* **Parsers:** Remove carriage returns from code ([9538b46](https://github.com/stencila/stencila/commit/9538b466cf517bd7548532a715059f63a14c953b))
* **R microkernel:** Don't try to install `parallel` package ([cad434d](https://github.com/stencila/stencila/commit/cad434d36bd95b2311273779f1edcff0f958beaf))
* **R microkernel:** Handle interrupts more gracefully ([e4a7782](https://github.com/stencila/stencila/commit/e4a778238803f9ddcbcc039174cede44bc8c44a0))
* **R microkernel:** Quote JSON properly on `set`; `unbox` on `get` ([1d68294](https://github.com/stencila/stencila/commit/1d68294a98484783505ed73addd309bcd240a997))
* **Rust:** Upgrade `schema` ([f74d850](https://github.com/stencila/stencila/commit/f74d850a2fa41230a470ca979972551a8902d81a))
* **UUIDs:** Add `PartialOrd` and `Ord` traits to allow sorting and searching ([80372bc](https://github.com/stencila/stencila/commit/80372bc54a105566fe3571af748a002d706ed0ec))
* **Web patches:** Apply patches for changes in `programmingLanguage` ([a69b4c9](https://github.com/stencila/stencila/commit/a69b4c9be56f618f7e0730019d1bfbb479bbf5ed))
* **Web patches:** Upgrade `schema` and add support for new executable code properties ([e3e9c76](https://github.com/stencila/stencila/commit/e3e9c76ffb12ca0502a29de2ebda3829bf381b3c))


### Features

* **Binaries:** Add `require_any` function to allow for alternatives ([cf95675](https://github.com/stencila/stencila/commit/cf95675d8377e122fc53ff1e7caa99ca556ebfe9))
* **CLI:** Add `--as` as an alias to `--display` ([817f047](https://github.com/stencila/stencila/commit/817f0478ced821426c7a87ed3d659468d7333e5e))
* **Dependency graph:** Add `update` function ([3ca0f50](https://github.com/stencila/stencila/commit/3ca0f5075b30f5cdb195880d2c1f16eaf9f49548))
* **Dependency graphs:** Store `ResourceInfo`s for each node ([1927c9c](https://github.com/stencila/stencila/commit/1927c9cbbde00f29f68c9d7b767665665c3750f0))
* **Documents:** Create dependency graph for documents ([1ff7278](https://github.com/stencila/stencila/commit/1ff7278167a14b293dce0f2f6073ab10acb12e87))
* **Documents:** Integrate execution planner  for executing documents ([e2a6588](https://github.com/stencila/stencila/commit/e2a65881d60d804449b2ce78294b1ad971cc1cb4))
* **Documents:** Make kernel and task inspection commands available for a document ([9ce04bf](https://github.com/stencila/stencila/commit/9ce04bf2106ac4848ab216058db1af7700692dea))
* **Events:** Add interrupt event topic ([d809da6](https://github.com/stencila/stencila/commit/d809da67afd822be6df73578d23811a51ad9ebb5))
* **Formats:** Add `normalize_title` function ([4c8e7fb](https://github.com/stencila/stencila/commit/4c8e7fba68bbb92879ab1ec88a151dbddea489f8))
* **Graph:** Add topological sorting ([8695e5b](https://github.com/stencila/stencila/commit/8695e5bb829034179ebaa9c36f87651334a98d2b))
* **HTML encoding:** Add support for new executable code properties ([2f0ae62](https://github.com/stencila/stencila/commit/2f0ae6200e21bb2aeec863c4c5f5a9e6fd6c0846))
* **Kernels:** Add `cancel_all` function ([5ef24fd](https://github.com/stencila/stencila/commit/5ef24fdc9762ebb3e6b323287c9496afea58beb1))
* **Kernels:** Add `forkable` to `Kernel` specification ([fd6e50b](https://github.com/stencila/stencila/commit/fd6e50baf2b867f7e40982dc53d824de70ffb9dd))
* **Kernels:** Add duration column in tasks display ([7f4eb0b](https://github.com/stencila/stencila/commit/7f4eb0b55679d52212c7dbf2042378de42cf9e96))
* **Kernels:** Cancel foreground tasks using `Ctrl-C` ([99d6214](https://github.com/stencila/stencila/commit/99d621424d34e86fe8bb627184bde3ca8f79b42c))
* **Kernels:** Clean up tasks ([fb0c051](https://github.com/stencila/stencila/commit/fb0c051ea03b933dead4b0bbd487348101b04978))
* **Kernels:** Display table of tasks ([032b50c](https://github.com/stencila/stencila/commit/032b50ccda57866d0d17dd2328c50633e1af9550))
* **Kernels:** Improved displays for `symbols`, and `queues` commands; move `cancel` ([7d466cc](https://github.com/stencila/stencila/commit/7d466ccab826a3e84d58872828d5f73af65b9680))
* **Node execution:** Add execution planning ([0cb081d](https://github.com/stencila/stencila/commit/0cb081daf6febb9efb2c4a772eeb034fb779fabf))
* **Node execution:** Add step concurrency for `Appearance` strategy ([f87588b](https://github.com/stencila/stencila/commit/f87588baa5bc678cde338842932e49d400dc3a2e))
* **Node execution:** Initial iteration of plan execution ([d3af771](https://github.com/stencila/stencila/commit/d3af7718e3ee79cb4571898c26316627e1183aad))
* **Node execution:** Match code nodes with kernels ([ebc574d](https://github.com/stencila/stencila/commit/ebc574d87a404902e8ad35e09f24ff83c4260d71))
* **Node execution:** Record code hashes and re-execute dependencies if needed ([690fd14](https://github.com/stencila/stencila/commit/690fd14390db7f34eb7b35cfcf17969c0ab17d9a))
* **Node execution:** Update execution related properties on code nodes ([7bbf032](https://github.com/stencila/stencila/commit/7bbf0326dd9e4589ed3b769e5a304e270bc64f3d))
* **Node patches:** Apply a patch with an `address` or `target` ([d6f48fd](https://github.com/stencila/stencila/commit/d6f48fd1fd104706c267399d84ffc8b5861792e2))
* **Parsers:** Add `code_hash` and `semantic_hash` properties ([6ab2abe](https://github.com/stencila/stencila/commit/6ab2abe25dcc9016f144cb4df2dabc26ff1aaf7d))
* **Parsers:** Allow code to be supplied as text on command line ([e5743ae](https://github.com/stencila/stencila/commit/e5743ae1008991ac840de6f3749237d7bd5eceb3))
* **Parsers:** Handle `[@pure](https://github.com/pure)` and `[@impure](https://github.com/impure)` tags in comments ([45bd823](https://github.com/stencila/stencila/commit/45bd8236a5bf06a64288f92d4b92756ddf35eb96))
* **Patches:** Add support for new executable code properties; make `value_html` return an option ([736c15a](https://github.com/stencila/stencila/commit/736c15abb4de16bd63adc8736e5175173eb52cd7))

## [0.137.1](https://github.com/stencila/stencila/compare/v0.137.0...v0.137.1) (2021-12-23)


### Bug Fixes

* **Documents:** Remove option to patch node when executing it ([8b00ced](https://github.com/stencila/stencila/commit/8b00ced68077d1184a1c301e9e91e86d0e600ef4))
* **IPYNB codec:** Do not decode preformatted text to `CodeBlock` ([cc91aa6](https://github.com/stencila/stencila/commit/cc91aa62cbb7728f889d7b1944fda42d7d945751))
* **Server:** Disconnect client on broken Websocket ([ae3b624](https://github.com/stencila/stencila/commit/ae3b62489cabfae8bd14d5a26f44cc5ce3724ce0))
* **Server:** Subscribe to event topics no more than once ([d6737c8](https://github.com/stencila/stencila/commit/d6737c88c48e476a48e2d60c3d64ae23daec76ad))
* **Web patches:** Fix patching of  `default` property of `Parameter` ([86f437e](https://github.com/stencila/stencila/commit/86f437e98de008ff3fc87f8908755d9703112c55))
* **Web patches:** Fix setting of parameter values ([f8d8453](https://github.com/stencila/stencila/commit/f8d845373adf423226f2a79498a715d91ca5b884))
* **Web patches:** Make selectors more specific to change parameter `value` ([33e6445](https://github.com/stencila/stencila/commit/33e6445f50b2c42bab6ca6a7893dc941b899d8ad))
* **Web patches:** Use `slotSelector` function for consistency ([b4bacd0](https://github.com/stencila/stencila/commit/b4bacd021d1da732098002dac37f8e550e6a7aa9))
* **Web:** Handle `ContentChangeEvent` where `detail` is a string ([0ee999a](https://github.com/stencila/stencila/commit/0ee999afa7117401e3ba778fc502ef8a54c1932c))

# [0.137.0](https://github.com/stencila/stencila/compare/v0.136.1...v0.137.0) (2021-12-22)


### Bug Fixes

* **HTML and patching:** Add support for patching `EnumValidator` ([ae202ab](https://github.com/stencila/stencila/commit/ae202abcf90b175cf4cec83c019ddd02378917bc))
* **HTML encoding:** Add `itemtype` to elements for `Parameter` `validator` and `value` ([38d3d3b](https://github.com/stencila/stencila/commit/38d3d3bc7ef5aad2af418a1fa22dbfb544e6cef6))
* **HTML encoding:** Improve encoding of `Parameter`and `Validator` nodes ([0cc2cf2](https://github.com/stencila/stencila/commit/0cc2cf28f2f5a492896c93ecf2159ad7c60397e6))
* **Kernels:** Mirror symbols at time of task dispatch ([1730083](https://github.com/stencila/stencila/commit/173008373fa7ba5613508524c5345582c5126938))
* **Kernels:** Use one queue per kernel, make sure that all tasks are stored with result subscription ([504d698](https://github.com/stencila/stencila/commit/504d6983c48484dc68c044d5e4e0a7c6435c2bae))
* **Microkernels:** Implement `exec_async` for async code execution tasks ([bd37356](https://github.com/stencila/stencila/commit/bd37356fa5e616335cd89a2fe9316c31b4bc7f54))
* **Microkernels:** Store the process id of kernel forks allowing them to be killed ([328a114](https://github.com/stencila/stencila/commit/328a1141d5f64ec48affdaed8e330ba821dd56a1))
* **Microkernels:** Use line separators when forking ([591b2d8](https://github.com/stencila/stencila/commit/591b2d802c558b475ba3f53bce4fdb32e831d184))
* **Patches:** Coerce `Parameter` after replacing any parameters ([7aa3a7c](https://github.com/stencila/stencila/commit/7aa3a7ceec7e02973530a200d48ae911db518b29))
* **Patches:** Fallback to parsing a JSON value as a JSON string ([cde4c11](https://github.com/stencila/stencila/commit/cde4c11a4ed985c566e09426dd40a552d5473062))
* **Python microkernel:** Don't generate stack trace for interrupts ([e4c1b16](https://github.com/stencila/stencila/commit/e4c1b1620c4404168ac2405cd116857164b21250))
* **R microkernel:** Exit gracefully when stdin is closed ([ce2e624](https://github.com/stencila/stencila/commit/ce2e62491c939c3f5bf4360541df268e6849ebd0))
* **UUIDs:** Add `try_from` for `&str` ([3a51f1f](https://github.com/stencila/stencila/commit/3a51f1fb387d54e37516b8bb54d5c09a1b8b6058))
* **Web patches:** Replace validator type ([5d47346](https://github.com/stencila/stencila/commit/5d47346f166ab765bc3b1e7aa4336740d4a4f9de))
* **Web patches:** Resolve attributes when they are proxy targets ([bf439ff](https://github.com/stencila/stencila/commit/bf439ff0f3c63d88863ed91ec4aa87ddab584c3c))
* **Web patches:** Should target select as well as input ([cc51737](https://github.com/stencila/stencila/commit/cc51737c40d0891752622dad8a2237d52a828c48))
* **Web:** Remove old temporary code for handling parameter change event ([94a3c93](https://github.com/stencila/stencila/commit/94a3c9337027f88cf1d2c794a982b45ab95d4a0c))


### Features

* **Client:** Listen for and handle Parameter component events ([6f29b2f](https://github.com/stencila/stencila/commit/6f29b2f2ae9f2760d54821a984df2b3a4361b364))
* **HTML encoding:** Add support for `Parameter.default` property ([21b80a8](https://github.com/stencila/stencila/commit/21b80a8d82199d0cabf412faf0a65c946eabf8da))
* **HTML encoding:** Support parameters with an `EnumValidator` ([94d1b36](https://github.com/stencila/stencila/commit/94d1b364d241a31f0ad55475ed8007fcb9a83bcd))
* **Kernels:** Maintain list of tasks and allow for `[@fork](https://github.com/fork)` and `[@back](https://github.com/back)` tags ([ce0e85e](https://github.com/stencila/stencila/commit/ce0e85e82b2dc8237af560f048b54c052dc3f999))
* **Kernels:** Queue tasks when kernels are busy ([c98a789](https://github.com/stencila/stencila/commit/c98a789dd730c7403262d4e51296a1ef82d912a2))
* **Markdown decoding:** Add initial support for representing parameters in Markdown ([6cf2360](https://github.com/stencila/stencila/commit/6cf23606d3d7d14a450bd91587489608f89d5426))
* **Markdown decoding:** Add support for representing parameters with `EnumValidator` ([caead09](https://github.com/stencila/stencila/commit/caead097f45e639931beb3270bb3ee7a6b1d2e4a))
* **Microkernels:** Allow tasks to be interrupted ([fc38e75](https://github.com/stencila/stencila/commit/fc38e75d1087e1690202274fca5067fc7fb252e5))
* **Microkernels:** Update kernel status for async tasks ([7af8c05](https://github.com/stencila/stencila/commit/7af8c0514a47a05f425d53df48b33d51432944b7))
* **Node coercion:** Add `coerce_to_validator`, implement `pattern` for strings ([23b9010](https://github.com/stencila/stencila/commit/23b9010c45b664ef83f490801c89556c4ef63830))
* **Patches:** Add patching for `Parameter` validators ([53e4724](https://github.com/stencila/stencila/commit/53e47245449e72fb68753eb0472083fef1fccb34))
* **Patches:** Add support for `Parameter.default` property ([ee0e5a1](https://github.com/stencila/stencila/commit/ee0e5a1d44fc94fc5e72fb9f8f06ee213ed0aeb2))
* **Web patches:** Add support for patching `Parameter` nodes ([02ffcdb](https://github.com/stencila/stencila/commit/02ffcdbf41340a38340bae4037ddf0c2cb7ca520))
* **Web:** Attempt to reconnect to server ([8665dd9](https://github.com/stencila/stencila/commit/8665dd907faac29e70c75145562404b930ec0486)), closes [#1198](https://github.com/stencila/stencila/issues/1198)

## [0.136.1](https://github.com/stencila/stencila/compare/v0.136.0...v0.136.1) (2021-12-20)


### Bug Fixes

* **dependencies:** update dependency @codemirror/view to ^0.19.35 ([6121550](https://github.com/stencila/stencila/commit/6121550c5ac901e08e99aa5eb7b987a4f5e3dfcc))
* **dependencies:** update dependency @elifesciences/pattern-library to v0.0.7 ([e7394a0](https://github.com/stencila/stencila/commit/e7394a0ea36d8c8b79da5394a3727cae3b0133d2))
* **dependencies:** update dependency @stencila/brand to v0.7.20 ([5636191](https://github.com/stencila/stencila/commit/56361916a51977e026c428c4de171e12952c1e9b))
* **dependencies:** update dependency i18next to v21.6.2 ([7f8a567](https://github.com/stencila/stencila/commit/7f8a567b63e71f630eef645d5d754c43825c1527))
* **dependencies:** update dependency i18next to v21.6.3 ([e9749b9](https://github.com/stencila/stencila/commit/e9749b94ee3c778920743e060ae2d0b321f0a0b7))
* **Dependencies:** Upgrade `futures` ([b04eb02](https://github.com/stencila/stencila/commit/b04eb023735458beb8e351d944f0ca5adca11818))
* **Desktop:** Fix bug preventing scrolling within project file list ([8b0ab01](https://github.com/stencila/stencila/commit/8b0ab01a13e00bbccad83dbcecc6322d0f8a6418))

# [0.136.0](https://github.com/stencila/stencila/compare/v0.135.0...v0.136.0) (2021-12-14)


### Bug Fixes

* **HTML encoding:** Use `<pre>` for `Node::String` to retain pre-formatting ([c7caf59](https://github.com/stencila/stencila/commit/c7caf59ab65acc25912f28f53ba845719e6d48ee))
* **Microkernels:** Receive `Object` results from kernel ([7fd9485](https://github.com/stencila/stencila/commit/7fd9485de9c2b9f27a78637d9ef762c58afd58b9))
* **Node bindings:** Remove patches schemas ([8b2370a](https://github.com/stencila/stencila/commit/8b2370abd7d6c2a6e9a42acc7a10418dbb5ea613)), closes [#1302](https://github.com/stencila/stencila/issues/1302)
* **Patches:** Implement operations other than replace ([c411910](https://github.com/stencila/stencila/commit/c4119101549fc7108c4f08d8edf42f52fe078872))
* **Patches:** Only publish non-empty patches ([2ae8248](https://github.com/stencila/stencila/commit/2ae824824772896a20ed50c07e0c7cf36cf68e43))
* **Python microkernel:** Do not add functions to local context ([6df27ed](https://github.com/stencila/stencila/commit/6df27edd99fac8ba0f387580454d15825a18586a))
* **R microkernel:** Evaluate code in its own environment ([6d3add1](https://github.com/stencila/stencila/commit/6d3add1f0a52ed42a20249bed04bd4d891bfb3ee))


### Features

* **HTML encoding:** Add initial iteration of HTML encoding for `Datatable` ([2d4150e](https://github.com/stencila/stencila/commit/2d4150e059b034e297b4bea57593d752487e57ba))
* **HTML encoding:** Add support for `Array` and `Object` nodes ([6020aef](https://github.com/stencila/stencila/commit/6020aefe943305d26c7fb101bb588fd37e426ae0))
* **HTML encoding:** Implement for `Primitive` nodes ([1dedc40](https://github.com/stencila/stencila/commit/1dedc4085fca99b09af838b4d94b92c3679d4b5e))
* **Patches:** Implement `Patchable` for `Object` node type ([a85b208](https://github.com/stencila/stencila/commit/a85b2087258091b8c1d63f56484b697894b8bbe4))
* **Web patches:** Add support for patching of `Array` and `Object` nodes ([e57c140](https://github.com/stencila/stencila/commit/e57c14084f394e40861211d31a73da975597ca26))

# [0.135.0](https://github.com/stencila/stencila/compare/v0.134.3...v0.135.0) (2021-12-14)


### Bug Fixes

* **Editor:** Fix typings for ProseMirror node views ([a4d9765](https://github.com/stencila/stencila/commit/a4d97650d61a364ddf001e7d4b148671653497cd))
* **Wilmore:** Fix width of CodeChunk elements ([0a25f61](https://github.com/stencila/stencila/commit/0a25f61c549bee92fd0e408313dd6351b763ff5d))


### Features

* **Editor:** Add CodeBlock and CodeChunk editor NodeViews ([664bafa](https://github.com/stencila/stencila/commit/664bafa3a0c9049437959855e8798b0e5711a016))
* **Editor:** Allow creating CodeChunks with ```! syntax ([7e17400](https://github.com/stencila/stencila/commit/7e1740046c332d120d048bf4799488ca94f26285))
* **Web:** Use events to inform components of executable languages ([98af473](https://github.com/stencila/stencila/commit/98af4736ea49d3eb2ae1fd4e47905b83e366acfe))

## [0.134.3](https://github.com/stencila/stencila/compare/v0.134.2...v0.134.3) (2021-12-13)


### Bug Fixes

* **Node bindings:** Remove patches schemas ([0fae139](https://github.com/stencila/stencila/commit/0fae139e9eb6e0133f8b52919c549bf8c26fe0db)), closes [#1302](https://github.com/stencila/stencila/issues/1302)
* **Node pointers:** Add fields containing nodes that need to be pointed to ([5bb6df7](https://github.com/stencila/stencila/commit/5bb6df70cd47261edf7af3a0fa42c15ccdacb218))
* **Patches:** Add timeout for string and vector diffing ([58def89](https://github.com/stencila/stencila/commit/58def89b669a4c2fe54a0322f0af3f960607d040))

## [0.134.2](https://github.com/stencila/stencila/compare/v0.134.1...v0.134.2) (2021-12-10)


### Bug Fixes

* **CI:** Fix Desktop client builds ([310b1d7](https://github.com/stencila/stencila/commit/310b1d7b78e8a8c1a1b2e67911c7a6ad1092ad62))

## [0.134.1](https://github.com/stencila/stencila/compare/v0.134.0...v0.134.1) (2021-12-10)


### Bug Fixes

* **HTML encoding:** Put `text` slot on `<pre>` element for `CodeBlock` ([800073c](https://github.com/stencila/stencila/commit/800073cdce73c4ff19a9bcbd5a3933796ec4ca1c)), closes [/github.com/stencila/designa/pull/268#discussion_r764363050](https://github.com//github.com/stencila/designa/pull/268/issues/discussion_r764363050)

# [0.134.0](https://github.com/stencila/stencila/compare/v0.133.1...v0.134.0) (2021-12-10)


### Bug Fixes

* **Bash microkernel:** Use `printf` ([bd0882b](https://github.com/stencila/stencila/commit/bd0882b88e916ced7d78cac136f10d9c5ab616d3))
* **Binaries:** Allow `require` for any binary; rename `list` command to `installable` ([55b1500](https://github.com/stencila/stencila/commit/55b150080e564b17b78fdf45bb817264afcb6636))
* **Binaries:** Always match on lowercase name ([1b181ad](https://github.com/stencila/stencila/commit/1b181ad66ce3226917613da974515dab952c8ab9))
* **Binaries:** Search for name or aliases of registered binaries ([0934732](https://github.com/stencila/stencila/commit/09347327f5f6c9e3b64165ee49edcd8d3e855548))
* **Binaries:** Use correct crate name ([8cc3590](https://github.com/stencila/stencila/commit/8cc359010149c22ce8d6d30ab3054a411d7f2080))
* **Binary:** Move `installations` back to trait so overrides of version are used ([d89b305](https://github.com/stencila/stencila/commit/d89b305f69961ebeaa62d2290ca36b6459c952aa))
* **Chrome binary:** Get version on Windows ([81afa41](https://github.com/stencila/stencila/commit/81afa41b26891fdea071be762c958c3ca7b73801))
* **Deno microkernel:** FIx semver requirement ([c30940c](https://github.com/stencila/stencila/commit/c30940c22c68aa21108f178169545cc902e06b65))
* **Jupyter kernel:** Add Jupyter  to log and error messages to clarify ([7b49e6b](https://github.com/stencila/stencila/commit/7b49e6b7d1ab6de956dfb508b12533d7a030ef7c))
* **Kernels REPL:** Default to getting symbol ([7c6af0b](https://github.com/stencila/stencila/commit/7c6af0b6158105b1d4e6154203a7f99d2acbc2ef))
* **Kernels:** Allow selector tags to have hyphens ([7b447c9](https://github.com/stencila/stencila/commit/7b447c973bf80935da2aaf1a5dd3a3de63ce66c6))
* **Kernels:** Fix escape sequences in old versions of Bash ([6cb0f6d](https://github.com/stencila/stencila/commit/6cb0f6d1f0bb47143cae9bee15cd1f74cdc96ba6))
* **Kernels:** Fix handling of paths with whitespaces on mac ([a34b241](https://github.com/stencila/stencila/commit/a34b24106836a6614e24b46244e882f5cadea64d))
* **Kernels:** When searching for running kernels also check against name ([1fde46c](https://github.com/stencila/stencila/commit/1fde46cc0ddb190924d6e714924729e63e9a4c4f))
* **Microkernels:** Add `READY` flag to protocol ([7ec3af1](https://github.com/stencila/stencila/commit/7ec3af1e47ea0b17d14eec0fb279f9cf5af8bff8)), closes [#1329](https://github.com/stencila/stencila/issues/1329)
* **Microkernels:** Add features for `binaries` crate ([1690ea8](https://github.com/stencila/stencila/commit/1690ea8c8228e781adfaecad5a950740c1157b86))
* **Microkernels:** Add lines other than those with `READY` flag ([ecd950d](https://github.com/stencila/stencila/commit/ecd950d4f016e48de3f346539b79d6ee8f6b8762))
* **Microkernels:** Allow compile on Windows where `nix` crate is not functional ([8c0e79d](https://github.com/stencila/stencila/commit/8c0e79d32fd69b92929f4b14a2c6d9e9cb1dc686))
* **Microkernels:** Allow for escaping of Unicode on Windows ([cb346d3](https://github.com/stencila/stencila/commit/cb346d3d4c083163775025b8ec5124b389ee3631))
* **Microkernels:** Update status of pipe failures ([a9a6854](https://github.com/stencila/stencila/commit/a9a6854d7b6af95476e93f2c32fb39334ee0b6bc))
* **Node kernel:** Fix line unescaping, override console methods ([9967d38](https://github.com/stencila/stencila/commit/9967d38f839e08bc3bde9b95c1f019cd6991b03f))
* **Pandoc binary:** Move Windows path to globs ([e55af70](https://github.com/stencila/stencila/commit/e55af7005c5da2ce444e52d96a13617a7c2b3de9))
* **Patches:** Replace, rather than diff,  Base64 `content_url`s of `MediaObject` types ([88bd9ca](https://github.com/stencila/stencila/commit/88bd9caba3c68c529c02b2aa2048a54ca968ef4e))
* **Python kernel:** Monkey patch `print` for multiple outputs; encode values and errors ([52d6d50](https://github.com/stencila/stencila/commit/52d6d50d803ac1c41f6b510ebed21379b86b7bf4))
* **R kernel:** Do not output from assignment on last line ([c716289](https://github.com/stencila/stencila/commit/c716289c14a502212a9184c63de5c34c29fc1d5f))
* **R kernel:** Error handling and encoding / decoding of values ([0c78b0a](https://github.com/stencila/stencila/commit/0c78b0a29b56eca7d9f21408a58ebbcba68e2812))
* **R microkernel:** Capture plots and avoid recursive print calls ([cfb5a42](https://github.com/stencila/stencila/commit/cfb5a427b5d87886bb663629709e42b013f38017))
* **R microkernel:** Handle the creation of user library ([cc4ccf8](https://github.com/stencila/stencila/commit/cc4ccf89894f565c69ed24b9093b0c2990a2cab0))
* **R microkernel:** Set `.libPaths` and ensure `requires()` is truely quiet ([80c2281](https://github.com/stencila/stencila/commit/80c22819c288c5f0987e2af900037964f92ea5b2))
* **R microkernel:** Suppress messages on install ([ca46d8a](https://github.com/stencila/stencila/commit/ca46d8a6683429b6ae9718f47a6ea4e9d0f17855))
* **R microkernel:** Suppress warnings when requiring ([d847313](https://github.com/stencila/stencila/commit/d847313944046332f0b52971114c859935bd0aa8))
* **R microkernel:** Unbox string outputs ([d8760ce](https://github.com/stencila/stencila/commit/d8760cee22dda5e6e711e5a4a7e5665cca57e9d7))
* **Rscript binary:** Update crate name ([3f41131](https://github.com/stencila/stencila/commit/3f4113168739f38d7cb0af98ea8d4a624c5a6be8))
* **Rscript binary:** Use correct casing ([47da877](https://github.com/stencila/stencila/commit/47da877935c642294dc2a63f1ed89dbeec9fabef))
* **Store kernel:** Update `get` to be `mut` ([0b1febd](https://github.com/stencila/stencila/commit/0b1febd37855cdb318f25e8aa381822ffcc071cd))
* **Web client:** Respect attribute aliases for `Add` operations ([5523797](https://github.com/stencila/stencila/commit/5523797641d45b3d4439ac106e42ef97bffdc2d0))


### Features

* **Bash microkernel:** Initial iteration of a ([c516aee](https://github.com/stencila/stencila/commit/c516aee9cc0573473086a1725fa50573985e201b))
* **Bash parser:** Add parser for Bash code ([2d9f530](https://github.com/stencila/stencila/commit/2d9f53009a9d47de6800832d8b040919d020d664))
* **Binaries:** Add `BinaryInstallation::interact` for interacting with long running processes ([19996fe](https://github.com/stencila/stencila/commit/19996fe348df3c70a45b89191cd79b0c383df270))
* **Binaries:** Allow glob patterns for binary paths; add `r` and `chromium` binary specs ([516d7a6](https://github.com/stencila/stencila/commit/516d7a65e38cdf9f14c5939c3304bd35c6abe377))
* **Binaries:** Expose functions for checking for existing installation ([094714c](https://github.com/stencila/stencila/commit/094714c5d523697f290e7f64bdd53fced4c9e730))
* **Deno kernel:** Add kernel for executing Typescript code ([9d68fa5](https://github.com/stencila/stencila/commit/9d68fa5ec6edd4d9dacaf253569bda4f9c5405c4))
* **Kernels:** Add `KernelSelector` for more precision in selecting kernel to execute in ([5c8b76c](https://github.com/stencila/stencila/commit/5c8b76c310f50bdadfd4cdd63350d14c3ed1fc28)), closes [#1328](https://github.com/stencila/stencila/issues/1328)
* **Kernels:** Integrate microkernels ([6bf692b](https://github.com/stencila/stencila/commit/6bf692b12d753c10c73bffdc2ba4d32956ff8d3a))
* **Kernels:** Support kernel forks ([ba34fa2](https://github.com/stencila/stencila/commit/ba34fa2456977fb5789588ce3c5175a542fe77c0))
* **Microkernels:** Add `MicroKernel`s as a lightweight alternative to `JupyterKernel` ([57f0c90](https://github.com/stencila/stencila/commit/57f0c902c7c3ba93291f9624940d2fc84d70db58))
* **Microkernels:** Add ability to specify which OSes a microkernel can run ([dbafd8e](https://github.com/stencila/stencila/commit/dbafd8e07baaed173fb5c43d6e1b3496b3786f83))
* **Node.js microkernel:** Initial iteration of a Node.js microkernel ([d4c4447](https://github.com/stencila/stencila/commit/d4c44476423e888e293ec13dbe320e2f46e5c988))
* **Python kernel:** Initial iteration of encoding for `numpy`, `pandas` and `matplotlib` values ([925d9ed](https://github.com/stencila/stencila/commit/925d9edeea150d71a0308259e82014346aef7ba3))
* **Python microkernel:** Initial iteration of a Python microkernel ([cada22f](https://github.com/stencila/stencila/commit/cada22f8020165988ca5f4eda52d5d427860b202))
* **R microkernel:** Handle conversion of data frames and plots ([2af6ad0](https://github.com/stencila/stencila/commit/2af6ad0f4d8fd96334e827e2e600f20d6feb77b5))
* **R microkernel:** Initial iteration of a R microkernel ([98325d7](https://github.com/stencila/stencila/commit/98325d7553fa21e9a05dcfea45cab46c94b8e5ab))
* **Rust parser:** Initial iteration of a parser for Rust ([abcf8f3](https://github.com/stencila/stencila/commit/abcf8f3a502fbd44526d93acd4e0229597fd57e5))
* **Zsh microkernel:** Add Zsh microkernel ([f2d2746](https://github.com/stencila/stencila/commit/f2d2746d9dcf88a770a90913d63e98542bc07885))

## [0.133.1](https://github.com/stencila/stencila/compare/v0.133.0...v0.133.1) (2021-12-05)


### Bug Fixes

* **dependencies:** update rust crate chromiumoxide to 0.3.2 ([b073064](https://github.com/stencila/stencila/commit/b0730644126fcbc27d3616cb8a435eb3b7673a15))
* **dependencies:** update rust crate derive_more to 0.99.17 ([7dbc666](https://github.com/stencila/stencila/commit/7dbc666028e3e9d7c77939f6d2d8f449097ca911))
* **dependencies:** update rust crate handlebars to v4.1.6 ([e210e59](https://github.com/stencila/stencila/commit/e210e59f3e51f623e9988c916d42215a2139b66e))
* **dependencies:** update rust crate reqwest to v0.11.7 ([c713ada](https://github.com/stencila/stencila/commit/c713ada7d42b0ebcd7221b3a53f6efd02e5da4d1))
* **dependencies:** update rust crate termimad to 0.19.3 ([28219a1](https://github.com/stencila/stencila/commit/28219a1a79e49c1623b8e880ac5dce1965a460f7))
* **tracing:** update rust crate tracing-subscriber to v0.3.3 ([3275e2b](https://github.com/stencila/stencila/commit/3275e2b9879e237453a7ad5aa0baba0b7a222043))

# [0.133.0](https://github.com/stencila/stencila/compare/v0.132.0...v0.133.0) (2021-12-03)


### Bug Fixes

* **Compile:** Assign `id` to node types that  will have custom elements ([eaefd56](https://github.com/stencila/stencila/commit/eaefd56e561a36b84b643e7c31643346be6e9460))
* **Editor:** Set element IDs for CodeBlocks in edit mode ([166b179](https://github.com/stencila/stencila/commit/166b1795163c6fbe6422024c4c2b0b5a9dfd5194))
* **HTML encoding:** Wrap `CodeBlock` elements in a `<stencila-code-block>` ([be33e01](https://github.com/stencila/stencila/commit/be33e0145cf112f973a10c5c6605a6fd20b8d2b4))
* **HTML encoding:** Wrap `CodeFragment` in a `<stencila-code-fragment>` ([ce148ec](https://github.com/stencila/stencila/commit/ce148ec772945cf0b05d03a1526b741fb86021cd)), closes [#1209](https://github.com/stencila/stencila/issues/1209)
* **Web editor:** Carry over `itemtype` so that the correct propery is changed ([c02824f](https://github.com/stencila/stencila/commit/c02824f61cd0a0fe5f83247f648dfd5e5410ffb4))
* **Web:** Ensure placeholder custom components render correctly ([c776289](https://github.com/stencila/stencila/commit/c7762892db169dc17221af8c29e8507bbee82d30))


### Features

* **Desktop:** Populate list of executable languages from server ([ee2a155](https://github.com/stencila/stencila/commit/ee2a155f76959b2079c2624445569d56a537a970))
* **Editor:** Remove original HTML after hydrating editor ([55bd1b6](https://github.com/stencila/stencila/commit/55bd1b6d9d4f42a5167e828327889f583bdc9bec))
* **Node bindings:** Expose `kernels` module in bindings ([44c30c0](https://github.com/stencila/stencila/commit/44c30c0281070fe3d92c6b1eb76916796bd8e156))
* **Web:** Populate list of executable Editor languages from server ([96f8815](https://github.com/stencila/stencila/commit/96f881511d9dc3348199301beaaa4722884f03d9))

# [0.132.0](https://github.com/stencila/stencila/compare/v0.131.0...v0.132.0) (2021-11-29)


### Features

* **Desktop:** Reduce number of themes, save changes to project settings ([39e9fc6](https://github.com/stencila/stencila/commit/39e9fc6db463fde9bbbca7be4577d7c1daa45860))

# [0.131.0](https://github.com/stencila/stencila/compare/v0.130.3...v0.131.0) (2021-11-29)


### Bug Fixes

* **dependencies:** update rust crate futures to v0.3.18 ([48bd76e](https://github.com/stencila/stencila/commit/48bd76ea7a9bbe538d4889a0ec4f41f5c0ed791b))
* **dependencies:** update rust crate schemars to v0.8.8 ([4c2e878](https://github.com/stencila/stencila/commit/4c2e87857ba0b6e901173fb77f9ab2ffccc7f552))
* **dependencies:** update rust crate strum to v0.23.0 ([9b959ac](https://github.com/stencila/stencila/commit/9b959ace2e17ec95364b334d7f9f3e8ac12b0d2b))
* **dependencies:** update rust crate strum_macros to v0.23.1 ([888aa25](https://github.com/stencila/stencila/commit/888aa25d2773e36e67b63c7d7377a5abe2b35361))
* **dependencies:** update rust crate termimad to 0.19.2 ([5b4c8e8](https://github.com/stencila/stencila/commit/5b4c8e8916f27a99845f50d55e878c2d3c4f85b2))
* **Desktop:** Don't show raw IPYNB in text editor ([b657bb6](https://github.com/stencila/stencila/commit/b657bb60016b07e0e2377712520e33b43d2c82f2))
* **Jupyter kernels:** Do not panic on `get` ([95dce3f](https://github.com/stencila/stencila/commit/95dce3f2fae66e5b949ef388ba1d9b6dfb99247a))
* **Node.js bindings:** Use new server API ([4acc4b8](https://github.com/stencila/stencila/commit/4acc4b8c3f844c3acd7bc5673fddb20f75ec6de8))
* **Node:** Expose server methods via dispatch ([a50658b](https://github.com/stencila/stencila/commit/a50658ba5ecab1890d46b12abd156876b0f727c0))
* **Preview:** Broaden range of document preview server ports ([315ad75](https://github.com/stencila/stencila/commit/315ad755b000a043266b0e36f6cd42b36f979bdc))
* **Preview:** Fix race condition when opening project ([fa36b51](https://github.com/stencila/stencila/commit/fa36b517f658f5e6b2c53fb24c84960182bca8a4))
* **R parser:** Use `rev` (not `ref`) to pin version ([e8753fc](https://github.com/stencila/stencila/commit/e8753fc43e3cf19764d521fbf396f77bb9be5ce3))
* **Server:** Add authorization to WebSocket handshake ([a6a4ba2](https://github.com/stencila/stencila/commit/a6a4ba295d1993cf8fbc5e3e8d1eb8585257e606))
* **Server:** Construct URL search component properly ([098fbf1](https://github.com/stencila/stencila/commit/098fbf1de78a6d0f35bfd27eb97b5774e762a327))
* **Server:** Handle path with spaces in them ([1f2a7b3](https://github.com/stencila/stencila/commit/1f2a7b3702bb7817c4b168d1662f92fc4663dd34))
* **Server:** Per project tokens and other improvements ([913b8a2](https://github.com/stencila/stencila/commit/913b8a2b781b1451d0368326a383c10d676459f9))
* **Server:** Print http URL that is clickable in console ([4c9cc5f](https://github.com/stencila/stencila/commit/4c9cc5f6be97c675382d3d99df468430fdd5a811))
* **Server:** Remove insecure endpoints; recognize insecure mode in handlers ([50f4dcc](https://github.com/stencila/stencila/commit/50f4dcc5765cdd2170bc93a00ccd5636dd9b098d))
* **Server:** Remove login edpoint and use query param instead; add `scope` to claims ([054bd22](https://github.com/stencila/stencila/commit/054bd22ffb78e62ca1261d41a1a7c296c9959537))
* **Server:** Require explicit stop before restart ([a814b00](https://github.com/stencila/stencila/commit/a814b0057be870a6ab9ff314bf51b6c7e6bf239a))
* **Server:** Stop server without deadlocking on clients; add `server show` and `server clients` ([d298372](https://github.com/stencila/stencila/commit/d298372b00d091f7a8b4004de92438d1a0df20d6))
* **Server:** Subscribe and unsubscribe to individual topics on behalf of clients ([3641897](https://github.com/stencila/stencila/commit/364189782a782eee2ca50911fbb4b8aee21e1ed5))
* **Server:** Unsubscribe when client is removed ([7a4589f](https://github.com/stencila/stencila/commit/7a4589fd9af1f5ccd57d729f0fa85420435c85bb))
* **Themes:** Fix theme colours and other artifacts ([8f36606](https://github.com/stencila/stencila/commit/8f3660690da55c66e13972cd003cedc593621b00))


### Features

* **Events:** Assign subscription ids to allow unsubscribing ([450b3dd](https://github.com/stencila/stencila/commit/450b3dd18921600af8d95d9f9b272bdfedd751a2))
* **Node.js bindings:** Add bindings for the `server` module ([ea2e512](https://github.com/stencila/stencila/commit/ea2e512d7706806d84d93303cd804648aafaa4b1))
* **Preview:** Start Web server for previewing documents ([f73ad5f](https://github.com/stencila/stencila/commit/f73ad5f4b27fea96bc5fa191ae8c09bb86b9d17f))
* **Server:** Allow home directory  and `traversal` option to be supplied ([04b4ac3](https://github.com/stencila/stencila/commit/04b4ac38f2a5edbedfd6bccd5429295fb75e00d7))
* **Server:** Allow starting and stopping of server ([b3210c8](https://github.com/stencila/stencila/commit/b3210c8c5bb6fcea6f3e180d5d23988bfbc7a0e6))
* **Server:** Generate directory listings ([98577f7](https://github.com/stencila/stencila/commit/98577f7fa1bada8b7181972538ee7cf507fc15ec))
* **Server:** Implement `traversal` option ([d7e62c4](https://github.com/stencila/stencila/commit/d7e62c4f4b49b1f39ae8412c1fb8f5cb0ef2e3e9))
* **Server:** Redirect to token-less URL ([49ba6ec](https://github.com/stencila/stencila/commit/49ba6ecdcabcf313a22172f1002e39ea8f2e5819))
* **Server:** Use another port if no port specified and default is used already ([68f19b6](https://github.com/stencila/stencila/commit/68f19b622361dd98bc9130ca75aff03de1614ca2))

## [0.130.3](https://github.com/stencila/stencila/compare/v0.130.2...v0.130.3) (2021-11-26)


### Bug Fixes

* **dependencies:** update rust crate handlebars to v4.1.5 ([b3cc04c](https://github.com/stencila/stencila/commit/b3cc04ce42f9f8388673612cb5704fd9b3e287e0))
* **dependencies:** update rust crate pyo3 to v0.15.1 ([5c4721f](https://github.com/stencila/stencila/commit/5c4721f5844780996f3af2d30232a7f1dd8f53ed))
* **dependencies:** update rust crate schemars to v0.8.7 ([3b70677](https://github.com/stencila/stencila/commit/3b7067713bbfddb5425202e5f636b6cd47293cd1))
* **dependencies:** update rust crate serde_json to v1.0.72 ([30fa335](https://github.com/stencila/stencila/commit/30fa3351137822a043fda1562722046578f63928))
* **Parsers:** Update to `tree-sitter` 0.20.1 ([8eb86aa](https://github.com/stencila/stencila/commit/8eb86aa71a120a4edb964a4263dff13f65bfdb48))
* **tracing:** update rust crate tracing-subscriber to v0.3.2 ([c2c7a24](https://github.com/stencila/stencila/commit/c2c7a24f4f924c9af61382badc633b05a589b73b))
* **tree-sitter:** update tree-sitter dependencies ([45700e2](https://github.com/stencila/stencila/commit/45700e2ad6d120e63672cb46753f5ed12bcae820))

## [0.130.2](https://github.com/stencila/stencila/compare/v0.130.1...v0.130.2) (2021-11-24)


### Bug Fixes

* **dependencies:** update codemirror ([449ff4f](https://github.com/stencila/stencila/commit/449ff4f0c1b9e2d899a2512685dd49aefade8e95))

## [0.130.1](https://github.com/stencila/stencila/compare/v0.130.0...v0.130.1) (2021-11-18)


### Bug Fixes

* **dependencies:** update docusaurus monorepo to v2.0.0-beta.9 ([a53b674](https://github.com/stencila/stencila/commit/a53b6740cd0afd0964a7fe004ee9d49cff83dea1))

# [0.130.0](https://github.com/stencila/stencila/compare/v0.129.1...v0.130.0) (2021-11-18)


### Bug Fixes

* **Patches:** Enabling patching of additional creative work types and properties ([ff88a8c](https://github.com/stencila/stencila/commit/ff88a8c8525c039f7000372774b85a9a213c23ed))
* **Web patches:** Warn, don't panic, when unable to resolve addresses ([e94c814](https://github.com/stencila/stencila/commit/e94c814f4e9fa67350d19dd4dc7dd53ad21304b5))


### Features

* **HTML encoding:** Encode `Date` nodes ([0ee3037](https://github.com/stencila/stencila/commit/0ee30371d180376ce7c69bcd317186dae6c28332))

## [0.129.1](https://github.com/stencila/stencila/compare/v0.129.0...v0.129.1) (2021-11-17)


### Bug Fixes

* **Dependencies:** Update `termimad` ([592141d](https://github.com/stencila/stencila/commit/592141df2d4b088209bb8d2a0bae0363ef11231e))

# [0.128.0](https://github.com/stencila/stencila/compare/v0.127.1...v0.128.0) (2021-11-15)


### Bug Fixes

* **dependencies:** update rust crate serde_json to v1.0.70 ([145ba1b](https://github.com/stencila/stencila/commit/145ba1b6e46ab06fa65440489f72f6ec2f1b673e))
* **dependencies:** update rust crate termimad to 0.18.0 ([e95f380](https://github.com/stencila/stencila/commit/e95f380e14258d0e9c5587b16b29b77337a69cfa))
* **dependencies:** update rust crate tokio to 1.13.0 ([6526155](https://github.com/stencila/stencila/commit/65261553a5fab3207b87a65c15ca7f169b04bf52))
* **dependencies:** update rust crate warp to v0.3.2 ([490cbbf](https://github.com/stencila/stencila/commit/490cbbf9ee5101031fd7256f95d45d27bb537dc4))


### Features

* **Server:** Embed and serve themes locally ([1c26cd1](https://github.com/stencila/stencila/commit/1c26cd1094d73e3dda61b86fe04ba1b42d14ff30))


### Performance Improvements

* **Server:** Use `Cache-Control` header for static assets ([03210e0](https://github.com/stencila/stencila/commit/03210e0faa82a13080ac00999d4d85453543e28f))

## [0.127.1](https://github.com/stencila/stencila/compare/v0.127.0...v0.127.1) (2021-11-13)


### Bug Fixes

* **CLI:** Update the version number of release ([4aa143f](https://github.com/stencila/stencila/commit/4aa143fdd08ce787e0d16a0f92cb72daa2fd80a6))
* **Logging:** Filter out `rustyline` debug log entries ([0e5a4c0](https://github.com/stencila/stencila/commit/0e5a4c09d57757f7c3e71d78a9c67fb183d399e2))

# [0.127.0](https://github.com/stencila/stencila/compare/v0.126.3...v0.127.0) (2021-11-12)


### Bug Fixes

* **HTML:** Do not strip cell type from cells in header rows ([c96c2e2](https://github.com/stencila/stencila/commit/c96c2e2b3cc9ddd07217576c6ba08b44978edc02))
* **HTML encoding:** Do not add non-existent slot names to error parts ([8d3cd0a](https://github.com/stencila/stencila/commit/8d3cd0a07da07fcd52d6e78723d331f64a7ed1a9))
* **HTML encoding:** Do not force media objects to blocks ([5476a45](https://github.com/stencila/stencila/commit/5476a450e2fc41eff1869b5dd50ee156685e2bec))
* **HTML encoding:** Encode `CodeError`s as custom `<stencila-code-error>` component ([890fbfc](https://github.com/stencila/stencila/commit/890fbfc33a850853668c893325d97f2c6c6e2ebd))
* **HTML encoding:** Encode `colspan` and `rowspan` properties of `TableCell` ([fadbd8c](https://github.com/stencila/stencila/commit/fadbd8cb4a5f4c6b30e0a13817a7ef30026ea8c0))
* **HTML encoding:** Implement `to_html` for `Table` components and create placeholder elements for optional properties ([92b1305](https://github.com/stencila/stencila/commit/92b1305a14789b1c06e788831fdc1471f6d7f92a))
* **HTML encoding:** Remove extraneous spaces between attributes ([213a348](https://github.com/stencila/stencila/commit/213a348f670303e7764987a558317e1087d6ee6c))
* **HTML encoding:** Translate `CreativeWork` nodes to blocks before encoding ([2ed5374](https://github.com/stencila/stencila/commit/2ed53746b9ce6283f84c7cd8c0dc4f42fea902d1))
* **HTML encoding:** Use placeholder elements for `Figure` and `CodeChunk` ([6a3465c](https://github.com/stencila/stencila/commit/6a3465c0d4802fa2e5f28d731a8011c0adffd792))
* **HTML encoding:** Various fixes to encoding of code chunks ([c2b0203](https://github.com/stencila/stencila/commit/c2b020323166372f5de020bea65bd1bd70e0a7ba))
* **HTML encoding:** Wrap strings in spans for consistency when applying patches ([b446d26](https://github.com/stencila/stencila/commit/b446d26aae80924fdc28b7cd0a69d4ee7605c929))
* **HTML Encoding & Patches:** Use lower kebab case for attributes; resolve `pre` text ([393bc1f](https://github.com/stencila/stencila/commit/393bc1feb2e620437d9ce904d677f84bb63ee407))
* **Jupyter kernels:** Get paths from `jupyter --paths` if possible ([ce8b13a](https://github.com/stencila/stencila/commit/ce8b13aacefd1dd00d0a65c384cd4b5bfce01fb4))
* **Markdown decoding:** Pass down header row type to cells ([e2be079](https://github.com/stencila/stencila/commit/e2be079b5aa9dd45581d4f40cc568d1842b11a1e))
* **Node compilation:** Handle data URIs ([fce92c6](https://github.com/stencila/stencila/commit/fce92c62033f42c641e13d199ad8d1bcc39887ed))
* **Pandoc decoding:** Pass down header row type to cells ([db1ed60](https://github.com/stencila/stencila/commit/db1ed60f123b39d1c0c04ea77aa948fa91626aec))
* **Patches:** Add `CodeChunkCaption` ([c364373](https://github.com/stencila/stencila/commit/c3643737ac2fbacc86ef27b85dd4783c2cc07674))
* **Patches:** Detect text DOM nodes during adddress resolution ([772a364](https://github.com/stencila/stencila/commit/772a364144807e19937cb3af6b563dcb751dfb71))
* **Patches:** Handle `label` and `caption` properties of `CodeChunk` nodes ([fe34b7c](https://github.com/stencila/stencila/commit/fe34b7c055ab304ed5d8f8dc26dc3b40b6f88ecb))
* **Patches:** Handle more types when serializing patches ([0745925](https://github.com/stencila/stencila/commit/074592530135e8445ca78810a95cf12348e8f207))
* **Patches:** Implement `Patchable` for more types and variants ([4d386e1](https://github.com/stencila/stencila/commit/4d386e17cda626e01d16fe4bf2489ab67dfea373))
* **Patches:** Reinstate diffing after execution; serialize JSON values ([4f672bc](https://github.com/stencila/stencila/commit/4f672bcba9b7bcf4b47ab9285efbda0ea39ff04f))
* **Web:** Allow for attribute aliases for properties ([2965924](https://github.com/stencila/stencila/commit/2965924574725f23c116d8c6810edfc47c75ba6f))
* **Web:** Convert operations where tag name needs to be changed ([6eab7db](https://github.com/stencila/stencila/commit/6eab7dbecbce288f922189a9635a7b9faf829ccb))
* **Web:** Use patch `value` and escape / unescape as needed for text DOM nodes ([c385be6](https://github.com/stencila/stencila/commit/c385be6a803520528e1aa04d008c27b60e2590ae))
* **Web client:** Add into placeholder elements for options ([772f5f4](https://github.com/stencila/stencila/commit/772f5f42c41ad9fdb8c412a5ae7a008553d51b10))
* **Web client:** Fix resolving of node type ([1d1a5f1](https://github.com/stencila/stencila/commit/1d1a5f18b730b35c34461d598459b9da7b3f1673))
* **Web client:** Handle editor events and consoldate in `documents` module ([44336bc](https://github.com/stencila/stencila/commit/44336bc2cb649fed4f4fb27585899441ca81973a))
* **Web patches:** Handle placeholder elements when patching optional properties ([251664e](https://github.com/stencila/stencila/commit/251664e9ac8c0a25c99b8f875714da0f7a835c74))
* **Web patches:** Improve `createFragment` ([9d54be5](https://github.com/stencila/stencila/commit/9d54be51e0d7b6680026ac0a7cd4b0b9ac81961b))
* **Web patches:** Insert a text node if one does not exist ([d50c073](https://github.com/stencila/stencila/commit/d50c073210a92fee8429fb031ac437f82253cb64))
* **Web patches:** Limit resolving single text node to spans ([49860a0](https://github.com/stencila/stencila/commit/49860a02c25de3803b4dcf62ff1817bd2739ca8c))
* **Web patches:** Use correct regex and document ([4827e54](https://github.com/stencila/stencila/commit/4827e54f5c91caede189bf186ec28f7ad7e08074))


### Features

* **Jupyter kernels:** List searched directories ([6d5a37a](https://github.com/stencila/stencila/commit/6d5a37acf12807b3c427c8493f8bb35aeb75300b))
* **Server:** Add option to not load WebComponents ([6a61f61](https://github.com/stencila/stencila/commit/6a61f61e9cd114020608f5223ed7776308da56aa))
* **Server:** Optionally serve components from local `static` folder ([a5148bb](https://github.com/stencila/stencila/commit/a5148bbef375dd6cbb944754e2308c928e914f89))


### Performance Improvements

* **Patches:** Do not set `html` when it is the same as `value` ([893e9e6](https://github.com/stencila/stencila/commit/893e9e6cac07f283dce0e985dd668a818a8e7e12))
* **Web patches:** Transform CodeMirror changes into `Operation`s ([81f140b](https://github.com/stencila/stencila/commit/81f140b0687f843307c5b70f8c4c646d0ada5314))

## [0.126.3](https://github.com/stencila/stencila/compare/v0.126.2...v0.126.3) (2021-11-12)


### Bug Fixes

* **dependencies:** update dependency @stencila/brand to v0.7.14 ([c3db756](https://github.com/stencila/stencila/commit/c3db7569ca90f8e4a68329a3f9c0565b06732334))
* **dependencies:** update dependency i18next to v21.4.2 ([af20c28](https://github.com/stencila/stencila/commit/af20c282f2f9b8fa1567f2c556341528c27719d7))
* **prosemirror:** pin dependencies ([3f36053](https://github.com/stencila/stencila/commit/3f360530aba15635c4cdb2750f5184def521f6b0))

## [0.126.2](https://github.com/stencila/stencila/compare/v0.126.1...v0.126.2) (2021-11-09)


### Bug Fixes

* **Documents:** Warn on errors rather than halting load; get the document before dumping it ([1a4e641](https://github.com/stencila/stencila/commit/1a4e641a859504b52859b53d5aa7aa85ca5d8aea))
* **Downloads:** Add user agent header to avoid 403s ([e41a666](https://github.com/stencila/stencila/commit/e41a666708fc40010de026909d78ac9c95779648))
* **Serving:** Fix symlink path ([349ade1](https://github.com/stencila/stencila/commit/349ade188441506597622ec9cc425314ed7bc180))

## [0.126.1](https://github.com/stencila/stencila/compare/v0.126.0...v0.126.1) (2021-11-08)


### Bug Fixes

* **dependencies:** update rust crate nom to 7.1.0 ([c064600](https://github.com/stencila/stencila/commit/c0646007c7f52be379f2fea07d3b3c63810b7297))
* **dependencies:** update rust crate pyo3 to v0.15.0 ([c4cfa17](https://github.com/stencila/stencila/commit/c4cfa1716f8a3b1e13b16226f8c1a17674a40f23))
* **Rust:** Turn on used features ([f81da7e](https://github.com/stencila/stencila/commit/f81da7e63ad58f9c7e8da720aa96ce2c3518dd76))
* **tracing:** update tracing dependencies ([dcd4ce9](https://github.com/stencila/stencila/commit/dcd4ce95df3002251796dd2bf3bbf29d2707ee47))
* **Tree-sitter:** Pin to 0.19.x ([c153852](https://github.com/stencila/stencila/commit/c1538526959b548c7f822b95117bcc9b83398dd6))

# [0.126.0](https://github.com/stencila/stencila/compare/v0.125.0...v0.126.0) (2021-11-08)


### Bug Fixes

* **CLI:** Enable `ansi_term` for `cli-pretty` feature ([72ad1df](https://github.com/stencila/stencila/commit/72ad1df46f6671f2c0325f80e99938b18e3e40e7))
* **CLI:** Enable interactive mode with correct feature name ([6d18181](https://github.com/stencila/stencila/commit/6d1818135292b81c3a0d1824147caacb03abab7e))
* **Codecs:** Get codec by label ([943c906](https://github.com/stencila/stencila/commit/943c9062e99a3056733f541503390037242429e7))
* **Codecs:** Use `codec-format` crate ([d4f94e5](https://github.com/stencila/stencila/commit/d4f94e55d328c114891eec376218f419c7f6c171))
* **dependencies:** update rust crate handlebars to v4.1.4 ([0ba5b0d](https://github.com/stencila/stencila/commit/0ba5b0dcb53badaeee0cc864fe6d9c78a1cd47b9))
* **dependencies:** update rust crate serde_json to v1.0.69 ([3e4990c](https://github.com/stencila/stencila/commit/3e4990cd9ff46154b352a302194e84d9412de7a7))
* **dependencies:** update rust crate termimad to 0.17.1 ([8095e12](https://github.com/stencila/stencila/commit/8095e12ea5ff90eae581b8c0636469f3843af9ba))
* **HTML codec:** Fix decoding of table row types ([067df8b](https://github.com/stencila/stencila/commit/067df8b1048b3a644b48220ca4d849cd40f16fce))
* **JSON Codec:** Use `coerce` function ([3a38403](https://github.com/stencila/stencila/commit/3a38403a0408d0c22bc63162e0371516c0acef19))
* **Jupyter kernels:** Use lowercase name when generating list of available kernels ([d466f59](https://github.com/stencila/stencila/commit/d466f593394c7d6a2026875b29821c8ed90dcc7a))
* **Kernels:** Start kernel when created; use id based on language ([404beef](https://github.com/stencila/stencila/commit/404beefce404712623f6d759faaae5577b47f5b1))
* **Markdown codec:** Pass text decoding function to `HtmlCodec` ([7bb4759](https://github.com/stencila/stencila/commit/7bb4759a2c6d1a0ac76cc9a0833f57f7f5519253))
* **Pandoc codec:** Ignore autogenerated heading ids ([1403200](https://github.com/stencila/stencila/commit/14032006b15cf03691dd662f13971fe3dcc8ed40))
* **Parsers:** Get parser by label ([0a1340f](https://github.com/stencila/stencila/commit/0a1340ff2112478e4e62aefc05fb05784daa456c))
* **Serve:** Allow to be run with minimal features ([6be5898](https://github.com/stencila/stencila/commit/6be5898629d0555a1747e38770aca24232b6ad13))
* **UUIDs:** Add `Display` and `PartialEq` implementations ([d303253](https://github.com/stencila/stencila/commit/d30325325b41a82c4015426eae758cc13d30bc1c))


### Features

* **Parsers:** Add `parsers` crate and CLI command ([d1e321c](https://github.com/stencila/stencila/commit/d1e321cf82902a616b18710ffadf13aa999bcb82))
* **UUIDs:** Add traits for custom types ([44c792b](https://github.com/stencila/stencila/commit/44c792ba9c619668e3891870d63d4895d3a70314))

# [0.125.0](https://github.com/stencila/stencila/compare/v0.124.0...v0.125.0) (2021-11-04)


### Bug Fixes

* **CLI:** Improve error reporting in interactive mode ([c237ee3](https://github.com/stencila/stencila/commit/c237ee339039bb5d377474ad6d5e919dee930881))
* **CLI:** Reduce verbosity of backtrace output ([49da3a0](https://github.com/stencila/stencila/commit/49da3a06903057396911ae3422cb5d2887421d41))
* **dependencies:** update dependency rpc-websockets to ^7.4.16 ([a252ce4](https://github.com/stencila/stencila/commit/a252ce4f08e8c4f31c8895f61978875e3cc3c016))
* **dependencies:** update rust crate jsonschema to v0.13.2 ([d60f4ad](https://github.com/stencila/stencila/commit/d60f4ad175252f91be9a1a97b6fddb905dc09ca7))
* **dependencies:** update rust crate termimad to v0.17.0 ([832e749](https://github.com/stencila/stencila/commit/832e749ec3601eccb3b64df15288070c99fb7284))
* **dependencies:** update rust crate tokio to v1.13.0 ([6edc95a](https://github.com/stencila/stencila/commit/6edc95a27f88c097551648bbca1f8184314d76b2))
* **dependencies:** update rust crate tokio-stream to v0.1.8 ([5a1b0a0](https://github.com/stencila/stencila/commit/5a1b0a0cacb6461bd61ff6116fab5db62a5d07d7))
* **Jupyter:** Improve startup; waiting for kernel to be ready ([d79c9ad](https://github.com/stencila/stencila/commit/d79c9ad9887a8a8dedf1edf6590e4e4c54d01f70))
* **Jupyter kernels:** Collect outputs and errors for each exec request ([5c7be71](https://github.com/stencila/stencila/commit/5c7be7124f74a7f0d74ab403d433c783848010d1))
* **Jupyter kernels:** Handle outputs and errors ([24c53e0](https://github.com/stencila/stencila/commit/24c53e050b7062fec54e2d54889e4111b443f67b))
* **Jupyter kernels:** Set correct permissions on files ([eb7c4e1](https://github.com/stencila/stencila/commit/eb7c4e1e7c5326ba08f784a00ee140ed39319025))


### Features

* **Calc kernel:** Improve error messages ([140523e](https://github.com/stencila/stencila/commit/140523eeb247c442c83fb0585ee9d575c943e96b))
* **Jupyter kernels:** Add error handling and message content types ([3d1092d](https://github.com/stencila/stencila/commit/3d1092d288a25f5100c27ed5538d5b8fb6d11249))
* **Jupyter kernels:** Allow connection to already running kernels ([3e4e744](https://github.com/stencila/stencila/commit/3e4e744e91e0f08a1847378aa713bb0c1f47cc6d))
* **Jupyter kernels:** Create connection file and start process ([0a5d707](https://github.com/stencila/stencila/commit/0a5d70705b0f44437fa3d6195473b86cc42831a6))
* **Kernels:** Add `start`, `stop`, `status` and `show` CLI commands ([5a5d30b](https://github.com/stencila/stencila/commit/5a5d30b3b05a39064af95309a4392da242e9cf4f))
* **Kernels:** Add ability to get a list of available language kernels ([5abd846](https://github.com/stencila/stencila/commit/5abd84605255c4d7c2cbd810e9b0965261c71d39))

# [0.123.0](https://github.com/stencila/stencila/compare/v0.122.0...v0.123.0) (2021-10-27)


### Features

* **Editor:** Add basic WYSIWYG editor menu ([39dd2f9](https://github.com/stencila/stencila/commit/39dd2f91a44c75be3ffeb07da8e07e2d8e111483)), closes [#1200](https://github.com/stencila/stencila/issues/1200)

# [0.122.0](https://github.com/stencila/stencila/compare/v0.121.0...v0.122.0) (2021-10-26)


### Bug Fixes

* **dependencies:** update dependency fp-ts to v2.11.5 ([009eed7](https://github.com/stencila/stencila/commit/009eed74575ab9e33eec427e9b356f1d0a4c015f))
* **dependencies:** update dependency i18next to v21.3.3 ([30c4559](https://github.com/stencila/stencila/commit/30c455947443553ba22af3ae0ebf9b4400d3d232))
* **dependencies:** update dependency lit to ^2.0.2 ([96988be](https://github.com/stencila/stencila/commit/96988bea040ff28e5592558e808c427adcdf12c9))
* **dependencies:** update dependency prosemirror-commands to ^1.1.11 ([e7ca347](https://github.com/stencila/stencila/commit/e7ca3471256744820ad5fe9711924f3399e4e281))
* **dependencies:** update dependency prosemirror-view to ^1.20.3 ([d7feff8](https://github.com/stencila/stencila/commit/d7feff8d10bd766c6269b353741688b4e39b4ca0))
* **dependencies:** update docusaurus monorepo to v2.0.0-beta.8 ([4fdd859](https://github.com/stencila/stencila/commit/4fdd8593b161cde1835b0756d58e96de043e2289))
* **dependencies:** update rust crate jsonschema to v0.12.2 ([571a5ca](https://github.com/stencila/stencila/commit/571a5ca4b1b42bd033e3edae57414054ff8d4e9b))
* **dependencies:** update rust crate reqwest to v0.11.6 ([3a99729](https://github.com/stencila/stencila/commit/3a99729ca2d83ff5518d3d1c9e1e3b44bb2a663a))
* **dependencies:** update rust crate serde_with to v1.11.0 ([4f81182](https://github.com/stencila/stencila/commit/4f811828e397ad67f27c0559cf5aa078a44083e3))
* **dependencies:** update rust crate structopt to v0.3.25 ([7c738cf](https://github.com/stencila/stencila/commit/7c738cf8f3a552c58b2a323d86186f9633f0acc7))
* **dependencies:** update rust crate strum to v0.22.0 ([987858e](https://github.com/stencila/stencila/commit/987858e181e4dba1c6786e6b06c59cb72b13d50f))
* **dependencies:** update rust crate strum_macros to v0.22.0 ([6e27fae](https://github.com/stencila/stencila/commit/6e27fae19d84ec4934074cf22623e71a7a73aa3c))
* **dependencies:** update rust crate termimad to v0.16.4 ([14e1cff](https://github.com/stencila/stencila/commit/14e1cffefef18993940aa7863c5212ce8ba1d03b))
* **Dependencies:** Use latest version of `png` crate ([a9763d7](https://github.com/stencila/stencila/commit/a9763d702822be5dc1da09b857f142e2edd1c74f))
* **Desktop:** Remove duplicated Window Close menu item ([b467ca1](https://github.com/stencila/stencila/commit/b467ca185ab0505098e80aa6a7657995a33ba2b6)), closes [#1176](https://github.com/stencila/stencila/issues/1176)
* **Editor:** Fix parsing of `CodeFragment` nodes ([0296876](https://github.com/stencila/stencila/commit/0296876b8627dc7baff8e31aac67a92fd4f4e6ed))
* **Editor:** Fix programming language update event ([cbf30f0](https://github.com/stencila/stencila/commit/cbf30f026bf598df4dfc836c3cfe615c65384ca3))
* **Editor:** Preserve node type when copy/pasting CodeBlock elements ([d3958b2](https://github.com/stencila/stencila/commit/d3958b22f428df38391252313da0046ac5428316))
* **Patches:** Ensure case conversion of property names in addresses ([227202b](https://github.com/stencila/stencila/commit/227202bba0002de8c05fd75dd545ad6ee96ca593)), closes [#1213](https://github.com/stencila/stencila/issues/1213)
* **Patches:** Serialization of value to JSON ([61523cb](https://github.com/stencila/stencila/commit/61523cb02ef83563b297dbf3f0bc92b31cf39091))


### Features

* **Editor:** Render CodeBlocks in a stencila-editor component ([e0aaf93](https://github.com/stencila/stencila/commit/e0aaf939a7822aa1283e225aad6fae6b4324d54f))
* **Editor:** Support setting CodeBlock language with Markdown syntax ([152b680](https://github.com/stencila/stencila/commit/152b680db21f2fd37c59dc95115985c71d44cf29)), closes [#1211](https://github.com/stencila/stencila/issues/1211)

# [0.121.0](https://github.com/stencila/stencila/compare/v0.120.1...v0.121.0) (2021-10-13)


### Bug Fixes

* **Deps:** Update dependencies ([b41ae00](https://github.com/stencila/stencila/commit/b41ae0034d72511c4827a08dab0c60f908b3e074))
* **Desktop:** Fix capturing of unhandled promise rejection errors ([e95b5e2](https://github.com/stencila/stencila/commit/e95b5e22ac512e990fb67edee9a54445e763c529))
* **Launcher:** Fix project directory name being clipped vertically ([561d197](https://github.com/stencila/stencila/commit/561d1977a6f5f709d7fc38de1e7c77b521260320))


### Features

* **Logs:** Capture all logs, & add filter UI to Desktop ([3a58f73](https://github.com/stencila/stencila/commit/3a58f73ca3848b2139fee46f635ccc64b4eaed7e))

## [0.120.1](https://github.com/stencila/stencila/compare/v0.120.0...v0.120.1) (2021-10-11)


### Bug Fixes

* **Article editor:** Add extra test for valid items ([c188226](https://github.com/stencila/stencila/commit/c18822667f2d40fb2f39894a856985278bbed73b))
* **Article editor:** Include ProseMirror editor styles ([8db95bc](https://github.com/stencila/stencila/commit/8db95bc93a2f05a24fce51527740e0e8713e83f4))
* **dependencies:** update dependency rpc-websockets to ^7.4.15 ([f2d6416](https://github.com/stencila/stencila/commit/f2d64163052da0ff813a28987784ed73a66fad9f))
* **dependencies:** update rust crate reqwest to v0.11.5 ([950ec62](https://github.com/stencila/stencila/commit/950ec62d5742ebb70f97351918d8a3cead7317e9))
* **dependencies:** update rust crate thiserror to v1.0.30 ([f8db6d2](https://github.com/stencila/stencila/commit/f8db6d23fd9f07cde2a54f6643fdf66997663cc9))
* **dependencies:** update rust crate tracing to v0.1.29 ([b7e871f](https://github.com/stencila/stencila/commit/b7e871fd65a42bb32b804ed61ed4d71aa558ea6f))
* **dependencies:** update rust crate tracing-subscriber to v0.2.25 ([c1c3342](https://github.com/stencila/stencila/commit/c1c334215c2e0a1670ff973b0bc451c4acbcfffb))

# [0.120.0](https://github.com/stencila/stencila/compare/v0.119.1...v0.120.0) (2021-10-11)


### Bug Fixes

* **Article editor:** Add tranformations for node types ([44ec0ae](https://github.com/stencila/stencila/commit/44ec0aebe84a17f1fe7cd3076de49e701dff5514))
* **Article editor:** Fix order attribute for ordered lists ([adf52cb](https://github.com/stencila/stencila/commit/adf52cb507ee091bf07fe42f1650ed5fed87413e))
* **HTML:** Fixes to list and table encoding for compatability with address resolving algorithm ([a57d4b0](https://github.com/stencila/stencila/commit/a57d4b0f2fa67f616e8b6a1e92485fb14dbd1985))
* **HTML Encoding:** Use attributes that are consistent with themes ([a0cbc9f](https://github.com/stencila/stencila/commit/a0cbc9f8c5f5c1c2cf62b0d9d48ff518be8fcfc2))
* **Node bindings:** Use oneOf instead of anyOf ([a2e0d81](https://github.com/stencila/stencila/commit/a2e0d8156edfd267a9f58af3fac2f728f90af368))
* **Patches:** Add `DeserializeOwned` bound to avoid manual`from_value` overrides; fix tests ([5c0cd10](https://github.com/stencila/stencila/commit/5c0cd1074f7a47d4df10fa3330abc11256972a29))
* **Patches:** Allow single item values for vectors ([a2a5558](https://github.com/stencila/stencila/commit/a2a5558d2561cff226ab6e7e529e94e5392a3c9f))
* **Patches:** Handle single item values ([b8ffeda](https://github.com/stencila/stencila/commit/b8ffedad4478a3a981f353c3d25184c35d5e58f2))
* **Rust:** Republish patches to other subscribers ([a02b40e](https://github.com/stencila/stencila/commit/a02b40e04e67a2de313ab00232fb587c6874959d))
* **Serve:** Return formats like Markdown as plain text ([d5355a6](https://github.com/stencila/stencila/commit/d5355a63e745805a63ac8d19a7a9deb9beb87fc2))
* **Web:** Exclude map files from embedding ([fd2ea89](https://github.com/stencila/stencila/commit/fd2ea89adfb2a220ce90b2a42d0caa5d024fa5ef))
* **Web:** Improve robustness of JSON patches ([921e881](https://github.com/stencila/stencila/commit/921e881f95a1df849458f39b51bd4338b7bd62d9))
* **Web:** Optimize browser bundle ([6938653](https://github.com/stencila/stencila/commit/6938653a58e3f0fcf7eeab01393164f2aa363cc1))
* **Web:** Use diffing to generate patches ([7f25135](https://github.com/stencila/stencila/commit/7f2513597842966ba5ee857904542f98a436bc53))
* **Web patches:** Add JSON diffing ([41ab4b0](https://github.com/stencila/stencila/commit/41ab4b0bc8bbc66b2f7331debfc7d58b9b27256f))
* **Web patches:** Allow for empty paragraphs ([b118e36](https://github.com/stencila/stencila/commit/b118e3664b5b4d37064f593e952d1ee59374dd7e))
* **Web patches:** Check for deep equality before returning replace ([3d62ee4](https://github.com/stencila/stencila/commit/3d62ee4e5eaea0fafbebcc0ed945ad7d0e573fac))


### Features

* **Article editor:** Add support for code fragments and blocks ([3501e69](https://github.com/stencila/stencila/commit/3501e69075c419f419088a5dfc82168b36a4d012))
* **Web:** Add article editor ([68601d0](https://github.com/stencila/stencila/commit/68601d096fd3b3d7b22ed514538332a374cec1f5))
* **Web patches:** Add JSON patching module ([2002a96](https://github.com/stencila/stencila/commit/2002a96f9e706663e8c0916dc72eda1e040185f5))
* **Web patches:** Diffing of strings ([ebf8e61](https://github.com/stencila/stencila/commit/ebf8e6101367a78464af8c547a968b195c02bf3a))

## [0.119.1](https://github.com/stencila/stencila/compare/v0.119.0...v0.119.1) (2021-10-06)


### Bug Fixes

* **CLI:** Ensure web module is built and embedded ([f04938d](https://github.com/stencila/stencila/commit/f04938d919f89dfdf85cbd5335f3e96a33084afe))
* **dependencies:** update rust crate similar to v2.1.0 ([e606746](https://github.com/stencila/stencila/commit/e60674625ebe955d27b28222d353b400ae2035ec))
* **ELife Source:** Add a user agent header to avoid 403 ([f15125b](https://github.com/stencila/stencila/commit/f15125b8d4846c7e9273884d8d6e571b47f9fd2f))

# [0.119.0](https://github.com/stencila/stencila/compare/v0.118.5...v0.119.0) (2021-10-03)


### Bug Fixes

* **CLI:** Add interactive as an alias ([5420cc7](https://github.com/stencila/stencila/commit/5420cc70c2902579ccdf7ca8dc9ece111f05db4c))
* **CLI:** Always enter interactive mode when option is supplied ([5b0bf7e](https://github.com/stencila/stencila/commit/5b0bf7e04fdf308299b180408789093958c81a4f))
* **CLI:** Change arrow directions for interactive mode command prefix ([da93388](https://github.com/stencila/stencila/commit/da9338840ed1ad1c02212c9f097619e68dd0cb35))
* **dependencies:** update rust crate pathdiff to v0.2.1 ([0d42a92](https://github.com/stencila/stencila/commit/0d42a921c19fe129f0ba674667612440fc7a79d3))
* **dependencies:** update rust crate schemars to v0.8.6 ([1d87126](https://github.com/stencila/stencila/commit/1d871262190303beb36e4063c6e190953fe6808a))
* **dependencies:** update rust crate termimad to v0.16.2 ([9e005ae](https://github.com/stencila/stencila/commit/9e005aef88e0c845f8da5b05526b13a69f28a744))
* **dependencies:** update rust crate tokio to v1.12.0 ([8ae8653](https://github.com/stencila/stencila/commit/8ae86530e50f81e36b93b9534bffa189f9a834f0))
* **DOM Patches:** Add JSON to add and replace operations for use on WebComponents ([45bf1cf](https://github.com/stencila/stencila/commit/45bf1cf74874a96608b63da01fba4d00c68bdb59))
* **Execute:** Correct function signature ([8fd8347](https://github.com/stencila/stencila/commit/8fd83477a5ca9b89011acc403cb8ae3f2d9d254c))
* **HTML encoding:** Use both class attribute and `meta` element for code language ([bba2864](https://github.com/stencila/stencila/commit/bba28649b86f4a9134d08536282b5766fca3e313))
* **HTML Encoding:** Fix `CodeExpression` output ([c839560](https://github.com/stencila/stencila/commit/c8395604b81ba029d326af3c0583fd49d07f3960))
* **Kernels:** Error if no matching language is found ([8e1959a](https://github.com/stencila/stencila/commit/8e1959a62572b6fcba609f05caafbca465386386))
* **Patches:** Add `cast_value` method ([2dc13ed](https://github.com/stencila/stencila/commit/2dc13edeb5fe7f1250d0fece0f0a7642c9d7975c))
* **Patches:** Fix handling of already boxed values ([6820881](https://github.com/stencila/stencila/commit/6820881a4a869b94f7e97529523e49907ca609c5))
* **Rust:** Update Schema : new `Null` type and no `type_name` method ([fa78233](https://github.com/stencila/stencila/commit/fa782338e08acbbb5e472dbcf72eea6de7f2278b))
* **Server:** Log errors on the server ([fe970d9](https://github.com/stencila/stencila/commit/fe970d9fdb55a7a947265630382eee436f2180a5))
* **Server:** Startup web client on load ([410741a](https://github.com/stencila/stencila/commit/410741ae8691c040272f1a8c91e8e99c167f5d65))
* **Web:** Implement move operation ([a58329b](https://github.com/stencila/stencila/commit/a58329bd23597c062f3c8bc42b52a4e039dc5782))
* **Web:** Make able to handle empty addresses for add and replace operations ([69b5f57](https://github.com/stencila/stencila/commit/69b5f5787692979f471c7a7ebaba0e7c8e71da87))
* **Web:** Quote slot in error messages for improve readability ([2fb45d5](https://github.com/stencila/stencila/commit/2fb45d59b09beeb32132700cf4746553fc08ca83))
* **Web:** Use graphemes when applying string patch operations ([1d6f725](https://github.com/stencila/stencila/commit/1d6f725fbc0ed1a66ff4e122bfee079ac4bf94d5))


### Features

* **Cacl kernel:** Execute `calc` expressions and patch outputs ([022ab96](https://github.com/stencila/stencila/commit/022ab96969df768e65736fb5c8d2e388c58c53dd))
* **Calc:** Add `calc` language ([46e8745](https://github.com/stencila/stencila/commit/46e874541c27194cf27454fdf305f8d402e5c953))
* **CLI:** Add `with` command ([f1e1beb](https://github.com/stencila/stencila/commit/f1e1beb4e3d96aee92005c70aa9f1423b640537b))
* **CLI:** Add shortcuts to allow appending and truncating the command prefix ([22f3f26](https://github.com/stencila/stencila/commit/22f3f2667b3c63cdf30882dac5f85b8bea90aedb))
* **CLI:** Allow `documents show` to show `content` and `root` ([2f592bf](https://github.com/stencila/stencila/commit/2f592bf83a7954359cbba6d29937e1fcb7e174a9))
* **Documents:** Add execute command ([8d213dd](https://github.com/stencila/stencila/commit/8d213ddfc10effefee285fcfc4c2873bf26e32f1))
* **Documents:** Add resolve and find functions ([26bb387](https://github.com/stencila/stencila/commit/26bb387435629b2b32af5cf15690d8f7a781d58d))
* **Documents:** Published `patched` events when documented is updated ([77f5778](https://github.com/stencila/stencila/commit/77f577885d5d9a4dd499c903b865199cf9477eaa))
* **HTML:** Initial encoding and decoding of parameters ([62d3cce](https://github.com/stencila/stencila/commit/62d3cce2247d44fd2c57618a77c70f3175e590f8))
* **HTML Encoding:** Add encoding for vectors of primitives ([a00ca9f](https://github.com/stencila/stencila/commit/a00ca9f0685eef32ce13113de21cb2797a889d4b))
* **Kernels:** Add initial iteration of kernels ([0838353](https://github.com/stencila/stencila/commit/0838353ebee779a123ee461b6b79bc5ff9a779fa))
* **Kernels:** Add mirroring of variables across kernels ([119fe88](https://github.com/stencila/stencila/commit/119fe884d9ad365cc071d4c58ab47b786baad442))
* **Kernels:** Instantiate and resolve using language compatability ([e683cd6](https://github.com/stencila/stencila/commit/e683cd6ce0c2a3ddfd74cf9a47531490e55c6625))
* **Kernels:** Only mirror variables if necessary ([dd1321f](https://github.com/stencila/stencila/commit/dd1321f743b5adae957a928db45600ea7e6211a0))
* **Patches:** Add address resolution ([c95ad21](https://github.com/stencila/stencila/commit/c95ad21603b2fc816b65269cd59a882596c68e3d))
* **Patches:** Add initial implementation of `DomOperation` ([a692e2b](https://github.com/stencila/stencila/commit/a692e2b648061fc350bab1bc4ec8b07de023e3c4))
* **Patches:** Allow patches to be applied at a specific id in a node tree ([02a1056](https://github.com/stencila/stencila/commit/02a1056d203d37ff7a8cc13b0e360339129b7968))
* **Server:** Add flag to run in background ([967e2a9](https://github.com/stencila/stencila/commit/967e2a9e3beadd3514292ce478530828e4051915))
* **Web:** Add patches module for applying `DomPatch`s sent by server ([9931425](https://github.com/stencila/stencila/commit/99314257a4ccafd33ec42cfcd5801890dd746504))

## [0.118.5](https://github.com/stencila/stencila/compare/v0.118.4...v0.118.5) (2021-09-28)


### Bug Fixes

* **dependencies:** update dependency @stencila/brand to v0.7.7 ([5a4b32a](https://github.com/stencila/stencila/commit/5a4b32a1393ff820de92b8cbcaed6c2bf96ca1c8))
* **dependencies:** update dependency i18next to v21 ([e189292](https://github.com/stencila/stencila/commit/e189292a2adb2477fe288a31e4b3814ff01fd641))

## [0.118.4](https://github.com/stencila/stencila/compare/v0.118.3...v0.118.4) (2021-09-26)


### Bug Fixes

* **dependencies:** update rust crate json5 to v0.4.1 ([dd7e08b](https://github.com/stencila/stencila/commit/dd7e08bd41f9476a2a56a95b2476cb81eafb043f))
* **dependencies:** update rust crate schemars to v0.8.5 ([82741f6](https://github.com/stencila/stencila/commit/82741f6671ddfedbb685bfb71d67b2611777593c))
* **dependencies:** update rust crate tracing-subscriber to v0.2.24 ([8fc8c66](https://github.com/stencila/stencila/commit/8fc8c66d5d8e45c461c8a514d863dd9081a53546))

## [0.118.3](https://github.com/stencila/stencila/compare/v0.118.2...v0.118.3) (2021-09-23)


### Bug Fixes

* **dependencies:** update dependency @sentry/electron to v2.5.4 ([96b009d](https://github.com/stencila/stencila/commit/96b009dcd0bdd11324f336fac74452ccced63b6a))
* **dependencies:** update dependency fp-ts to v2.11.3 ([3f3451d](https://github.com/stencila/stencila/commit/3f3451dd4597b2bac58073caf51c495628337429))

## [0.118.2](https://github.com/stencila/stencila/compare/v0.118.1...v0.118.2) (2021-09-19)


### Bug Fixes

* **Config:** Remove unecessary validate attributes ([61108b9](https://github.com/stencila/stencila/commit/61108b95d0c123b46dc05c9459b96b96ba2b21fe))
* **dependencies:** update rust crate flate2 to v1.0.22 ([3cb0237](https://github.com/stencila/stencila/commit/3cb02375445c4c2dffcd279fe50b346de7951cfa))
* **dependencies:** update rust crate json5 to v0.4.0 ([d5e5350](https://github.com/stencila/stencila/commit/d5e5350a0b9ec8bac3be885adc080a2a968d9604))
* **dependencies:** update rust crate schemars to v0.8.4 ([14b6d9f](https://github.com/stencila/stencila/commit/14b6d9f49a7fbfc7cd74ebd7a31b2d818791efa7))
* **dependencies:** update rust crate serde_json to v1.0.68 ([65d844e](https://github.com/stencila/stencila/commit/65d844ef6dc563ecdec66598a73bcadfc51faeb5))
* **dependencies:** update rust crate tracing to v0.1.28 ([29b9479](https://github.com/stencila/stencila/commit/29b947920b20cdb2d8c93ce04ee44f2c9b876b12))
* **dependencies:** update rust crate tracing-subscriber to v0.2.23 ([ba94992](https://github.com/stencila/stencila/commit/ba94992ba06493416782490e638444dd49d84f36))

## [0.118.1](https://github.com/stencila/stencila/compare/v0.118.0...v0.118.1) (2021-09-15)


### Bug Fixes

* **dependencies:** update dependency @sentry/electron to v2.5.3 ([1494bf7](https://github.com/stencila/stencila/commit/1494bf79ba0f7622421cf4b83b9daafdc6fdc514))
* **dependencies:** update dependency @stencila/brand to v0.7.4 ([8a03e6f](https://github.com/stencila/stencila/commit/8a03e6fa50a7e670462305ae056c35dc1ca916bf))
* **dependencies:** update dependency i18next to v20.6.1 ([dcd61c8](https://github.com/stencila/stencila/commit/dcd61c8fdca16cc6cfdf61e0d10ff60a00cd8e8c))

# [0.118.0](https://github.com/stencila/stencila/compare/v0.117.0...v0.118.0) (2021-09-14)


### Bug Fixes

* **Documents:** Make serialization of relations more robust and less lossy ([018ad39](https://github.com/stencila/stencila/commit/018ad3992cd3b8de3119f7eb81cf6ee0cbf0a564)), closes [#1118](https://github.com/stencila/stencila/issues/1118)


### Features

* **Plugins:** Remove mention of Plugins from desktop client ([871f7a6](https://github.com/stencila/stencila/commit/871f7a6c289258c2784e5718b8776340debad177)), closes [#1137](https://github.com/stencila/stencila/issues/1137)


### Performance Improvements

* **Graph:** Remove Graph update listeners when closing Graph view ([e96d02d](https://github.com/stencila/stencila/commit/e96d02d4ab325cfea39771bd5cfe0bc868053729))

# [0.117.0](https://github.com/stencila/stencila/compare/v0.116.1...v0.117.0) (2021-09-13)


### Bug Fixes

* **IPYNB Encoding:** Encode article metadata ([0712026](https://github.com/stencila/stencila/commit/071202659d1645e284c5fbb2ff98f2823f4b9b6b))
* **IPYNB Encoding:** Encode image outputs ([00e3da2](https://github.com/stencila/stencila/commit/00e3da2ebdb73eae57a46391e1bb3a2bbf977edd))
* **IPYNB Encoding:** Indent using one space ([57bd63f](https://github.com/stencila/stencila/commit/57bd63f8b122ea9f73aac9cfe9ade3b2f88133a6))
* **Markdown:** Remove dollar-brace code expression syntax due to clash with math syntax ([a17580b](https://github.com/stencila/stencila/commit/a17580b1bb7a1bfaa5ac64d3710bf7c978ba8dfa))
* **Markdown & IPYNB:** Allow default language to be supplied ([64229e5](https://github.com/stencila/stencila/commit/64229e5b85c42008ba906ab274ecac3026f5310d))


### Features

* **IPYNB:** Add decoding and encoding of Jupyter Notebooks ([4ee5129](https://github.com/stencila/stencila/commit/4ee5129dffb41f8630a0a6b5507c467833ca942c))
* **IPYNB:** Add encoding of Jupyter notebooks ([5fe7ed9](https://github.com/stencila/stencila/commit/5fe7ed9d3dbf9f1ff1fd72f676cf357f757ec26f))
* **IPYNB:** Convert pre-formatted text output to `CodeBlock` ([31d7b63](https://github.com/stencila/stencila/commit/31d7b633414681d80325df0224d8e90a0da8d156))
* **IPYNB:** Convert stderr streams and errors into `CodeError`s ([ca59335](https://github.com/stencila/stencila/commit/ca59335c12fc2f764a9a4ed7d58d10a9dadc0345))
* **IPYNB:** Decode plain text cell outputs into nodes where possible ([231341c](https://github.com/stencila/stencila/commit/231341c1fba8ce9b4d6392b0721b9690054d0d3d))
* **IPYNB:** Handle Plotly and Vega outputs ([5c2d090](https://github.com/stencila/stencila/commit/5c2d090a4de92c22f6388bea116227fa8ad9d858))
* **IPYNB:** Handle top level metadata in notebook ([f4491f6](https://github.com/stencila/stencila/commit/f4491f6cdb7ef35ae0136634876529b5e964b9c4))
* **MD, IPYNB:** Support syntax for inline code nodes ([eccf426](https://github.com/stencila/stencila/commit/eccf4260b739fca18b04eb4e7120003ac379892c))

## [0.116.1](https://github.com/stencila/stencila/compare/v0.116.0...v0.116.1) (2021-09-12)


### Bug Fixes

* **dependencies:** update rust crate handlebars to v4.1.3 ([ee65be4](https://github.com/stencila/stencila/commit/ee65be4287d08e24eafdb00f8f0f07024a17a3df))
* **dependencies:** update rust crate serde_yaml to v0.8.21 ([c45a920](https://github.com/stencila/stencila/commit/c45a92045b1d2f7b6a2738060cfa2efa39388a23))
* **dependencies:** update rust crate sha2 to 0.9.8 ([bc66834](https://github.com/stencila/stencila/commit/bc66834e7012a89f24458ae7361ed44bccc975c4))
* **dependencies:** update rust crate similar to v2 ([a55eeb3](https://github.com/stencila/stencila/commit/a55eeb37007695d25d540b16e58df56d83ed822c))
* **dependencies:** update rust crate termimad to v0.16.1 ([f43f150](https://github.com/stencila/stencila/commit/f43f150fc356601604b5cc08001a59ccb2961842))

# [0.116.0](https://github.com/stencila/stencila/compare/v0.115.0...v0.116.0) (2021-09-09)


### Bug Fixes

* **Block patches:** Add fields for heading ([a5ccc74](https://github.com/stencila/stencila/commit/a5ccc74c86c6710edcbeb70d0dc36ffeb005de3f))
* **Document merge:**  Make CLI command usable as a Git merge driver ([2810b25](https://github.com/stencila/stencila/commit/2810b2529d9e21134d41b28f8cce6edbf9a0b1ea))
* **Documents:** Use `debug` instead of `warn` log level ([bcf6af6](https://github.com/stencila/stencila/commit/bcf6af6c259b687ed9796a0f8c89d862255e5c85)), closes [#1135](https://github.com/stencila/stencila/issues/1135)
* **Patches:** Include type name of structs in hash ([28d410f](https://github.com/stencila/stencila/commit/28d410fd31dcdabb7bb65c96579f08ee5e4be6a4))
* **String patches:** Ignore linter warning which broke tests ([eb50280](https://github.com/stencila/stencila/commit/eb50280c1dc99452281174d74cb038e1f71e1c6e))
* **String patches:** Make unicode character aware ([2f122e4](https://github.com/stencila/stencila/commit/2f122e438ba568ca50b46081df814bd7e12a6224))
* **String patches:** Remove move operations ([6ecaa15](https://github.com/stencila/stencila/commit/6ecaa153502e83fa57272987e351b89eca247bea))
* **String patches:** Various fixes and generative testing ([7212a47](https://github.com/stencila/stencila/commit/7212a474c88e22eef8c68dab9a59c2fb50419e0b))
* **Vector patches:** Apply transform operations ([0b06cbc](https://github.com/stencila/stencila/commit/0b06cbcdff034415312962a1b9357e0363272167))
* **Vector patches:** Fix backwards moves ([0ba5262](https://github.com/stencila/stencila/commit/0ba5262450b6cfbd5c2427151ddfb6b9951ccf2f))
* **Vector patches:** Fix issue when nested replacements ([23dcbf7](https://github.com/stencila/stencila/commit/23dcbf7d5f9032dca7742fbc99688ea48e84dde2))
* **Vector patches:** Fix issue with indexing replacements ([01f1ca1](https://github.com/stencila/stencila/commit/01f1ca11154726692cc17228f191323c2696c4b4))
* **Vector patches:** Only match add operations at top level ([844fe67](https://github.com/stencila/stencila/commit/844fe678ea4c7bd3ff8de131b2a74e26a606b0ab))


### Features

* **Atomics patches:** Implement apply patch ([814e723](https://github.com/stencila/stencila/commit/814e723256bac40b0b792998f87df10219902167))
* **Document diffs:** Generate unified diffs in alternative formats ([f378a06](https://github.com/stencila/stencila/commit/f378a063eb07d60cb5d05d76a46bfa98b801e07a))
* **Inline content:** Implement patching for inline content nodes ([3f116bb](https://github.com/stencila/stencila/commit/3f116bbff9cfab9860b71a1d24909f575025c6c8))
* **Option patches:** Implement apply patch ([0717721](https://github.com/stencila/stencila/commit/071772133ce7050b3bed51a325a2ad08c60a0185))
* **Patches:** Add diff and merge CLI commands ([700cc47](https://github.com/stencila/stencila/commit/700cc47927dea38a01159bd17c3ce3bc39e56d73))
* **Patches:** Introduce functions and traits for diffing and patching document nodes ([1610291](https://github.com/stencila/stencila/commit/1610291295b644b8e5b0615163ef45ba585612e9))
* **String patches:** Add move operation ([4aa3e1f](https://github.com/stencila/stencila/commit/4aa3e1ff63f1dd909784d3736367df6e9173a5f7))
* **Vector patches:** Fine grained operations for replacement items ([731d852](https://github.com/stencila/stencila/commit/731d852b84e0f780246c0fc264fab08a78755044))
* **Vector patches:** Implement forward moves ([9cf4f33](https://github.com/stencila/stencila/commit/9cf4f33f11f27f7c695a3fe214e11bc98ecc34fd))

# [0.115.0](https://github.com/stencila/stencila/compare/v0.114.1...v0.115.0) (2021-09-09)


### Bug Fixes

* **Server:** Check and add option for run-as-root; add docs ([b4376d3](https://github.com/stencila/stencila/commit/b4376d3221b41ca6372d56bced583ea156462e2a))
* **Server:** Handle disconnections ([0d1106d](https://github.com/stencila/stencila/commit/0d1106d3dbceae285cf4c0c85b499a156d4279ec))
* **Server:** Improve error handling,; dedicated WebSocket path ([4a04b2f](https://github.com/stencila/stencila/commit/4a04b2f629cb408bcc49a988c3f80af22bba7ae7))
* **Server:** On;y run sudo check on systems where it is available ([e526cd7](https://github.com/stencila/stencila/commit/e526cd7700ad14d22480e86f6bed56e8ba4af04c))
* **Server:** Warning when key is set on command line ([ad086d7](https://github.com/stencila/stencila/commit/ad086d76098ffcc28352c0ded3c1f6ff11f2c4fc))
* **Session:** Finer grained subscriptions ([b78cbdb](https://github.com/stencila/stencila/commit/b78cbdbd98c960497a7fa0333a31df073a5880b2))
* **Web:** Client takes id ([b8e6fbf](https://github.com/stencila/stencila/commit/b8e6fbffd76863039716b5370ff3c34aa0ff112e))


### Features

* **Compile:** Identify all entity nodes ([950b1a2](https://github.com/stencila/stencila/commit/950b1a2d2a3337a5172b8be4da44724c00656e89))
* **HTML Encoding:** Encode ids on nodes ([5e6ad57](https://github.com/stencila/stencila/commit/5e6ad571fce9ecf50f3a246ee3d784c67fe61a78))
* **Server:** Manage clients and their subscriptions ([2761105](https://github.com/stencila/stencila/commit/276110597a2950d5fdfcfa68acbdfa6c7f6553ee))
* **Sessions:** Initial implementation of sessions ([2b658d7](https://github.com/stencila/stencila/commit/2b658d71cd6c23491bb9fe69db1cd5351fafeeaa))
* **Web:** Add main sessions functions ([78230d2](https://github.com/stencila/stencila/commit/78230d2cf1a3275feb5b39078a0650c24099fb71))
* **Web RPC:** Add handling of `documents` functions ([362dda6](https://github.com/stencila/stencila/commit/362dda6e14cc278e62f520d6742ed4cae89a735a))

## [0.114.1](https://github.com/stencila/stencila/compare/v0.114.0...v0.114.1) (2021-09-05)


### Bug Fixes

* **dependencies:** update docusaurus monorepo to v2.0.0-beta.6 ([1b7c8f6](https://github.com/stencila/stencila/commit/1b7c8f6ad2ee556b4f7f89244c69379c437bd287))
* **dependencies:** update rust crate flate2 to v1.0.21 ([4d696b2](https://github.com/stencila/stencila/commit/4d696b20d4f23f86bce4b882e251ea5d282439c3))
* **dependencies:** update rust crate futures to v0.3.17 ([d466145](https://github.com/stencila/stencila/commit/d46614528544afff3c70439f84c9ac72a7f39109))
* **dependencies:** update rust crate pyo3 to v0.14.5 ([48337ba](https://github.com/stencila/stencila/commit/48337bab052595572247a7692191d5f4541e7cc7))
* **dependencies:** update rust crate rust-embed to v6.2.0 ([1e705f0](https://github.com/stencila/stencila/commit/1e705f0b4fd5a0bfdf75d8bbd50652249bc7c414))
* **dependencies:** update rust crate rustyline to v9 ([92ca10c](https://github.com/stencila/stencila/commit/92ca10c4be941b6c8810314e35f3ea09b83adb1d))
* **dependencies:** update rust crate serde_with to v1.10.0 ([b37260b](https://github.com/stencila/stencila/commit/b37260b968ea57e5cc22e4f6fc16a32bce2ade75))
* **dependencies:** update rust crate structopt to v0.3.23 ([84628eb](https://github.com/stencila/stencila/commit/84628eb20f337791271bd02c43f99415f4c65925))
* **dependencies:** update rust crate termimad to v0.16.0 ([d96156a](https://github.com/stencila/stencila/commit/d96156ade09bb0744b253f53ae6ad7db583731c7))
* **dependencies:** update rust crate thiserror to v1.0.29 ([5ab61cf](https://github.com/stencila/stencila/commit/5ab61cf926e617bca875425ac9c7318dbb760e97))
* **dependencies:** update rust crate tokio to v1.11.0 ([1373a2e](https://github.com/stencila/stencila/commit/1373a2e8b932ab3569f3a66c567f82b5b42c15e5))

# [0.114.0](https://github.com/stencila/stencila/compare/v0.113.0...v0.114.0) (2021-09-01)


### Bug Fixes

* **Deps:** Only require `rust-embed` once; upgrade ([9e16213](https://github.com/stencila/stencila/commit/9e16213211d1e2efa4a26cdbbfdf3e7694096301))
* **Icons:** Fix rendering of icon components ([5e772c4](https://github.com/stencila/stencila/commit/5e772c4c3a32f90929b2cb8853f12226fe513d7c))


### Features

* **Desktop:** Add document state indicator icon to tabs ([3b5a571](https://github.com/stencila/stencila/commit/3b5a5717436652b1576d12a9ca417d4d3f4861e9))
* **Editor:** Add keyboard shortcuts for cycling between document tabs ([dc714c6](https://github.com/stencila/stencila/commit/dc714c689ce67f0aee054f40fbe454d64b588ddb))

# [0.113.0](https://github.com/stencila/stencila/compare/v0.112.0...v0.113.0) (2021-08-31)


### Bug Fixes

* **Binaries:** Do not clear `REQUIRES` map to avoid deadlock ([d317c08](https://github.com/stencila/stencila/commit/d317c08a700cc00afe0632ff3389e9f97a270b5a))
* **Compile:** Move to using strings for hashes ([013c513](https://github.com/stencila/stencila/commit/013c513286027822d4a0442df0f72096b6d416c8))
* **Dependencies:** Upgrade Schema ([29808ab](https://github.com/stencila/stencila/commit/29808abc7b914153052e11e1e4275860fa0bff2b))
* **Documents:** When writing as other format ensure standalone ([07e33a9](https://github.com/stencila/stencila/commit/07e33a9c94fad92fcdbbe68d9d0c87bf2db47486))
* **Formats:** Allow decoding of RPNGs ([b196d42](https://github.com/stencila/stencila/commit/b196d427887ba721b76009befa9da90836a9b210))
* **HTML:** Use consistent attribute name for programming language ([f9dbfb9](https://github.com/stencila/stencila/commit/f9dbfb9888b438b915119d31bdb8db0319a35461))
* **HTML encoding:** Use an ordered map to avoid re-ording of affiliations ([7cc1dea](https://github.com/stencila/stencila/commit/7cc1deaa8aa78293cba3e43bc0b2c0e30bb2b0ac))
* **Makdown decoding:** Use title and caption ([ca46470](https://github.com/stencila/stencila/commit/ca464708bb759866d99efdba359406c4e6d7874a))
* **Markdown decoding:** Handle code chunks and expressions ([c158436](https://github.com/stencila/stencila/commit/c15843687a9ccb943ca67e10368f4a235af937f9))
* **Markdown decoding:** Trim code chunk language ([d5a4763](https://github.com/stencila/stencila/commit/d5a476323316aa2943db42a3bf0e87438690d2eb))
* **Pandoc decode:** Use title and caption ([f9fb2ec](https://github.com/stencila/stencila/commit/f9fb2ec79657fa2e52b388b70feb295cf002aed8))
* **Pandoc decoding:** Also check for node URL when decoding ([8873697](https://github.com/stencila/stencila/commit/887369707334cd1bcdacbbb37f12de6a2d746540))
* **PNG encoding:** Return early if possible ([6cd52a9](https://github.com/stencila/stencila/commit/6cd52a905e916b381df325aa1ca2e91ba06a325c))
* **R markdown:** Handling of specific format for code chunks and expressions ([9975b42](https://github.com/stencila/stencila/commit/9975b42087a997d83752cd6d8041d2994b28dd0b))
* **R Markdown:** Implement encoding ([b7cb681](https://github.com/stencila/stencila/commit/b7cb681cf946b5b8960bbf60c69a06f95daa74cc))


### Features

* **CLI:** Add option for `convert` to stdout ([eae08fc](https://github.com/stencila/stencila/commit/eae08fc1a9ebb4506ee3862244ec41c8035b599d))
* **Encoding JSON:** Add option for compact or indented ([5ad37af](https://github.com/stencila/stencila/commit/5ad37af9dd883d99bf05410480e52918e9c5bace))
* **HTML:** Encoding and decoding of code nodes ([4deafef](https://github.com/stencila/stencila/commit/4deafef336fd0029bf7dde96f545aad7b0fe6c26))
* **Markdown encoding:** Encode code expressions and chunks ([da64b64](https://github.com/stencila/stencila/commit/da64b6429b275231e2e8c758fd5c9081f26702ca))
* **Pandoc:** End-to-end encoding and decoding for code ([7d0d12d](https://github.com/stencila/stencila/commit/7d0d12d2145a2ca3bf0b81f6553c0d07f3b5d78b))
* **Pandoc encoding:** Encode to code chunks to RPNGs ([c2c7148](https://github.com/stencila/stencila/commit/c2c714841905088024c610a3581229db50aaf427))
* **RPNG:** Initial version of encoding and decoding ([ad30b3e](https://github.com/stencila/stencila/commit/ad30b3eebde6e2c707cf591bb09b4e6044afde35))

# [0.112.0](https://github.com/stencila/stencila/compare/v0.111.1...v0.112.0) (2021-08-30)


### Bug Fixes

* **Desktop:** Close launcher window when opening Project using file browser ([391fc1d](https://github.com/stencila/stencila/commit/391fc1db2cfe8a0eed8a41a35d5403d632638ef5))
* **Desktop:** Don't crash when reloading project window ([7f21255](https://github.com/stencila/stencila/commit/7f212554ad7166a15f08bfbeb1f07ca6e075b5da))
* **Desktop:** Fix ordering of Recent Projects list ([01e5081](https://github.com/stencila/stencila/commit/01e5081d4a64b88b1ffb37b4266196c4c461820c))


### Features

* **Desktop:** Add sidebar nav to Project window ([87b8896](https://github.com/stencila/stencila/commit/87b88961877695a6af314fae397988a9a1ac5ff5))
* **Graphs:** Add UI for rendering Project Graph in Desktop client ([48ae974](https://github.com/stencila/stencila/commit/48ae974b2f4bb2f9d00460c23adf23f7bf3eaa52))

## [0.111.1](https://github.com/stencila/stencila/compare/v0.111.0...v0.111.1) (2021-08-29)


### Bug Fixes

* **dependencies:** update docusaurus monorepo to v2.0.0-beta.5 ([f98ed31](https://github.com/stencila/stencila/commit/f98ed310655393a98b5b7d25b4ce17287a4da340))
* **dependencies:** update rust crate neon to v0.9.1 ([1a76f13](https://github.com/stencila/stencila/commit/1a76f1341fd93f96a01c7c03725daf549c79a515))
* **dependencies:** update rust crate pyo3 to v0.14.4 ([dab290d](https://github.com/stencila/stencila/commit/dab290d3cd76e116adc58cf9ae459718f0923441))
* **dependencies:** update rust crate serde to v1.0.130 ([12f2fb7](https://github.com/stencila/stencila/commit/12f2fb7ef863d9bb7fea0ca0826faddded2728d9))
* **dependencies:** update rust crate serde_json to v1.0.67 ([de10000](https://github.com/stencila/stencila/commit/de1000085aa8c18c8586f75b4760c9bb663d4c9a))
* **dependencies:** update rust crate serde_yaml to v0.8.20 ([e4648ce](https://github.com/stencila/stencila/commit/e4648ce6c07f5c725fe36d61756693da80173781))
* **dependencies:** update rust crate sha2 to 0.9.6 ([259d857](https://github.com/stencila/stencila/commit/259d857a833cb7e5f53c7b85cfcdb431175bcaf0))
* **dependencies:** update rust crate termimad to v0.15.0 ([485c1fc](https://github.com/stencila/stencila/commit/485c1fc174627498f93841f947679745499f1ce3))

# [0.111.0](https://github.com/stencila/stencila/compare/v0.110.1...v0.111.0) (2021-08-27)


### Bug Fixes

* **Documents:** Overwrite document relations rather than always extending it ([3d9a4e2](https://github.com/stencila/stencila/commit/3d9a4e254d7ecf0ad32335f851a7515cc2fc1ce6))
* **Documents:** Remove file:// scheme when creating resource ([744fb3f](https://github.com/stencila/stencila/commit/744fb3f8385a6b6e12d74d4e8c816435a8548456))
* **Project graphs:** Always add the main file ([755c12c](https://github.com/stencila/stencila/commit/755c12ca3aaa9061f47399ae7affff4dd5900e33))
* **Project graphs:** Remove the project file path prefix when serializing ([72d26ba](https://github.com/stencila/stencila/commit/72d26ba994d7668b3358bc3bd5dffab250f74179))


### Features

* **Project graphs:** Recompile when there are file changes ([bdef1e3](https://github.com/stencila/stencila/commit/bdef1e383dbabd06a05b9ae857571cec986b74be))

## [0.110.1](https://github.com/stencila/stencila/compare/v0.110.0...v0.110.1) (2021-08-22)


### Bug Fixes

* **dependencies:** update rust crate nom to v7.0.0 ([7fe48a0](https://github.com/stencila/stencila/commit/7fe48a0b1f6db7559acf3418a07cbb01cd9c5432))
* **dependencies:** update rust crate pyo3 to v0.14.3 ([4ea92eb](https://github.com/stencila/stencila/commit/4ea92ebe37ce3068930738f251aa89605bd051f2))
* **dependencies:** update rust crate rust-embed to v6.0.1 ([5c684f8](https://github.com/stencila/stencila/commit/5c684f8a30139e8fcf58bb43bde7bd779964dd13))
* **dependencies:** update rust crate rustyline-derive to v0.5.0 ([d0194d5](https://github.com/stencila/stencila/commit/d0194d5291e996338260196cd4671abaa78b6fb9))
* **dependencies:** update rust crate serde to v1.0.128 ([ad97ef7](https://github.com/stencila/stencila/commit/ad97ef7be3c3df080fb9dd7d9db2b319dd899fd9))
* **dependencies:** update rust crate serde_yaml to v0.8.19 ([34d46b8](https://github.com/stencila/stencila/commit/34d46b8b85bd946c3036db0da97d7502ba707a04))
* **dependencies:** update rust crate tracing-subscriber to v0.2.20 ([73625ee](https://github.com/stencila/stencila/commit/73625eefce913dfbf0211973cf7e5c4c9b14d10c))

# [0.110.0](https://github.com/stencila/stencila/compare/v0.109.2...v0.110.0) (2021-08-18)


### Bug Fixes

* **CLI:** Do not highlight content when using non-TTY devices ([dfc40dd](https://github.com/stencila/stencila/commit/dfc40ddba6a3de0fc23a88395ae4c3ea722c7283))
* **Code analysis:** Allow expressions for first arg when detecting R write files ([add8741](https://github.com/stencila/stencila/commit/add8741913c113c580bd8ffd97b093b32717741d))
* **Compile code:** Use forward slash when merging paths ([cb802c6](https://github.com/stencila/stencila/commit/cb802c64835224f8998dbac82e987f8980b4ac4f))
* **Dependencies:** Upgrade to Schema v1.11.0 ([e288bf6](https://github.com/stencila/stencila/commit/e288bf61f9b820c467d452dec43b9233ca1bfa7e))
* **File paths:** Use `lexiclean` for cross-platform path normalization ([a3e5775](https://github.com/stencila/stencila/commit/a3e5775607854cdf84ac6d4e77e46e38a0281828))
* **Graphs:** Serialize paths as Unix forward slash paths ([c201e15](https://github.com/stencila/stencila/commit/c201e1556d97a724c9f68c3dcee36c4f9eb41eaa))
* **Project graphs:** Avoid cycles when walking over files ([cd7441a](https://github.com/stencila/stencila/commit/cd7441a7becfb521b4d2440e4b7ec09cdad0307a))
* **Project graphs:** Improve DOT visualizations ([dae57f3](https://github.com/stencila/stencila/commit/dae57f3442a6e8f5db3146b6b2d914ef6701ccec))
* **Project graphs:** Use absolute paths for resources ([eca490c](https://github.com/stencila/stencila/commit/eca490ce9e603f17724a4836ccdaf5de84215445))
* **Projects:** Do not walk over subject in triple ([f4b0112](https://github.com/stencila/stencila/commit/f4b011258a82e85ae363adb50fd525349c3e2135))
* **Python and Javascript code analysis:** Enable ranges ([761a1f8](https://github.com/stencila/stencila/commit/761a1f8cf4473e0bae84ccd19e9468961407c2ca))
* **R and Python code analysis:** Capture ranges for reads, writes and imports ([978a2d3](https://github.com/stencila/stencila/commit/978a2d36b538acb34b79cd541f0f64ac40ee21bc))
* **R code analysis:** Ignore attributes ([19870da](https://github.com/stencila/stencila/commit/19870da23e6b2e53b76dfc6e900afcc0603064dd))
* **R code analysis:** Use correct function name ([c71dbcb](https://github.com/stencila/stencila/commit/c71dbcb0aadff7ac87dfa36a161b8eece61a4d25))


### Features

* **Code analysis:** Add ranges to relations ([f5b75b7](https://github.com/stencila/stencila/commit/f5b75b7b13a71f1ce7578b966192b14f8b45d25c))
* **Code analysis:** Allow manual overrides using tags in comments ([8784e05](https://github.com/stencila/stencila/commit/8784e05ac43c4a0003144272f0b0466c8983fc0f))
* **Code analysis:** Decode and compile entire source code files ([9707eef](https://github.com/stencila/stencila/commit/9707eef281fd65eecfdb57e54b9755c8b2460817))
* **Code analysis:** Detect files read for JavaScript ([7a0bf41](https://github.com/stencila/stencila/commit/7a0bf4177415adb598fabbf8b5f5d4a04d014f7f))
* **Code analysis:** Detect files read for Python and R ([60a0450](https://github.com/stencila/stencila/commit/60a04506215625b45a18bf495137c109ed77d344))
* **Code analysis:** Detect files written in JavaScript, Python and R ([e9b25a7](https://github.com/stencila/stencila/commit/e9b25a72e5280b6f07791f3564c3a68a89c11ba9))
* **Compile:** Add code compilation for dependency analysis for CodeChunks etc ([cf55b6b](https://github.com/stencila/stencila/commit/cf55b6b5c681cb4907094b6a760cd0a61bb29591))
* **Dependency graphs:** Include variable and function dependencies for R; visualization for projects ([652101d](https://github.com/stencila/stencila/commit/652101d0c98d055f85126b403b1cbe4f5e4255e9))
* **Documents:** Get the SHA-256 of a document ([d65939c](https://github.com/stencila/stencila/commit/d65939c26f35f0e590613c37bc117a1057e80103))
* **Graphs:** Add alternative visualization formats ([996296a](https://github.com/stencila/stencila/commit/996296acb0b952785d35ca26afd5b83586bca09a))
* **Include:** Allow documents to be included within others ([e9ab21f](https://github.com/stencila/stencila/commit/e9ab21f100e2d533568d3eb20aaa0ced4fb60a62))
* **JavaScript code analysis:** Detect assignments ([32264cc](https://github.com/stencila/stencila/commit/32264ccd96a133f457a17e36568363a3c1ddc41c))
* **JavaScript code analysis:** Detect usage of symbols ([21f127e](https://github.com/stencila/stencila/commit/21f127e71eb96d060ee2eeff510e5286a5dae5fa))
* **Node.js:** Allow project graph to be obtained in `dot` and other formats ([4d37304](https://github.com/stencila/stencila/commit/4d37304120af4cead62665bccf42684dec1bf179))
* **Project conversion:** Allow definition of conversion between files ([c3c574e](https://github.com/stencila/stencila/commit/c3c574ec51c01060de1b60da73438455ab16697f))
* **Project graphs:** Add sources and associated files ([4e9db6d](https://github.com/stencila/stencila/commit/4e9db6dcb89189ed10bd3d3a59798c77d91c1b4f))
* **Project graphs:** Export related JSON schemas ([d4745c3](https://github.com/stencila/stencila/commit/d4745c36d3f5aadb31696f2fcc1a6045b9a80157))
* **Project graphs:** Include document parameters ([c0db190](https://github.com/stencila/stencila/commit/c0db19056f02aa39cdd779f1875d7aae90d776f6))
* **Project sources:** Add flag for whether or not source is active ([ab94670](https://github.com/stencila/stencila/commit/ab9467066a19f1d87f15f44f8e48704a0a6df704))
* **Python code analysis:** Detect assignments ([374667b](https://github.com/stencila/stencila/commit/374667ba6c1f1e37d1c4527becb09d6fd298ec43))
* **Python code analysis:** Detect usage of symbols ([daf107e](https://github.com/stencila/stencila/commit/daf107e2242a7d6d47d3a94bc76a72fb398ff257))
* **R code analysis:** Improve inference of the type of assigned symbols ([db744d7](https://github.com/stencila/stencila/commit/db744d79e0264eacca1a561bced6079d313eadd3))
* **TypeScript code analysis:** Add analysis of TypeScript code ([17d14e2](https://github.com/stencila/stencila/commit/17d14e24cb750e8fcd25d92ec9e72a37fcae595d))

## [0.109.2](https://github.com/stencila/stencila/compare/v0.109.1...v0.109.2) (2021-08-16)


### Bug Fixes

* **dependencies:** update dependency @stencila/schema to v1.10.1 ([44c045c](https://github.com/stencila/stencila/commit/44c045c4d3c4c3dec3a159c86abd43c479ad3282))
* **dependencies:** update rust crate handlebars to v4.1.2 ([3c2f026](https://github.com/stencila/stencila/commit/3c2f02691d250531f8ccebaf94f852fc3b8e0a1c))
* **dependencies:** update rust crate pyo3 to v0.14.2 ([efab7b4](https://github.com/stencila/stencila/commit/efab7b4f0f0f0e75f0d1cfbe65a9fd3889ae0f40))
* **dependencies:** update rust crate tar to v0.4.37 ([4eaa530](https://github.com/stencila/stencila/commit/4eaa530a85a148c7ee5719ee427ae32892b1a92e))
* **dependencies:** update rust crate termimad to v0.14.2 ([307e963](https://github.com/stencila/stencila/commit/307e963783cd1347602e886f6b290f4ff77ec6d7))
* **dependencies:** update rust crate tokio to v1.10.0 ([9ea2d33](https://github.com/stencila/stencila/commit/9ea2d33608f8c0dc76673c38faf5be2b1538b189))

## [0.109.1](https://github.com/stencila/stencila/compare/v0.109.0...v0.109.1) (2021-08-08)


### Bug Fixes

* **dependencies:** update rust crate nom to v7.0.0-alpha2 ([43ffa9c](https://github.com/stencila/stencila/commit/43ffa9cbb2e1647c686e4854b47fc1f0481f3fb1))
* **dependencies:** update rust crate syntect to v4.6.0 ([7e6d7af](https://github.com/stencila/stencila/commit/7e6d7af38359d3c7cd76c301fb974c8a6c3fe5c7))
* **dependencies:** update rust crate termimad to v0.14.1 ([898293e](https://github.com/stencila/stencila/commit/898293e8fe0b7de273864cbe016736635eb51dd8))

# [0.109.0](https://github.com/stencila/stencila/compare/v0.108.0...v0.109.0) (2021-08-06)


### Features

* **Config:** Add config settings for editors ([9106e25](https://github.com/stencila/stencila/commit/9106e25aacb14ac46e0d5f917b15e2ff1cf84774))
* **Config:** Publish events when config is set or reset ([62ab17a](https://github.com/stencila/stencila/commit/62ab17a958b671e55ada33b2b8fcce8c2c709d63))

# [0.108.0](https://github.com/stencila/stencila/compare/v0.107.1...v0.108.0) (2021-08-06)


### Bug Fixes

* **Documents:** Convert content if necessary on load; check that binary file exists on update ([a1b8382](https://github.com/stencila/stencila/commit/a1b83827276518dc9757a8f478387ac614eb85dd))


### Features

* **Documents:** Add "Save as…" functionality to Desktop ([c8c3daa](https://github.com/stencila/stencila/commit/c8c3daa51269d7b8f22597224a1452c0344e8bf6))

## [0.107.1](https://github.com/stencila/stencila/compare/v0.107.0...v0.107.1) (2021-08-04)


### Bug Fixes

* **Tabs:** Fix spacing around tab close icon on Linux & Windows ([cb0b9aa](https://github.com/stencila/stencila/commit/cb0b9aa0eeacbefc4c83c5e8ea014ba697dd28b9))

# [0.107.0](https://github.com/stencila/stencila/compare/v0.106.0...v0.107.0) (2021-08-04)


### Bug Fixes

* **Desktop:** Fix crash on non Mac operating systems ([008adc1](https://github.com/stencila/stencila/commit/008adc178252f23dd38c7fbf330f36a647728957)), closes [#1059](https://github.com/stencila/stencila/issues/1059)


### Features

* **Desktop:** Add ability to view session logs in app ([bea03bb](https://github.com/stencila/stencila/commit/bea03bbcbc081c941715de4d559e76ba0dad1e15))

# [0.106.0](https://github.com/stencila/stencila/compare/v0.105.0...v0.106.0) (2021-08-03)


### Features

* **CLI:** Highlight output in non-interactive mode ([0d39278](https://github.com/stencila/stencila/commit/0d392782326fd0d82ff6a3f1de293ac7cb965d7b))

# [0.105.0](https://github.com/stencila/stencila/compare/v0.104.1...v0.105.0) (2021-08-02)


### Bug Fixes

* **dependencies:** update dependency fp-ts to v2.11.1 ([1def782](https://github.com/stencila/stencila/commit/1def7829262eceaac1ea71f72b668be5c43ae815))
* **Onboarding:** Don't create new Onboarding window if it exists already ([57a2f5b](https://github.com/stencila/stencila/commit/57a2f5bdffb9c8cd4434439e2fefc16111d019b1))
* **Settings:** Standardize spelling of settings items ([7fddc8e](https://github.com/stencila/stencila/commit/7fddc8eb5ead1d68bd785e6b92839ddf9500c8f0))


### Features

* **Desktop:** Enable "New Project" workflow ([431f3c5](https://github.com/stencila/stencila/commit/431f3c56ae2645d264875c77ccc39f896e5946c4))

## [0.104.1](https://github.com/stencila/stencila/compare/v0.104.0...v0.104.1) (2021-08-01)


### Bug Fixes

* **dependencies:** update docusaurus monorepo to v2.0.0-beta.4 ([b9c5680](https://github.com/stencila/stencila/commit/b9c568034f454c64d166ce522d5ca8c298277e73))
* **dependencies:** update rust crate async-trait to v0.1.51 ([d53ed76](https://github.com/stencila/stencila/commit/d53ed76fc2ebcf642f9d7a80c7cc046d4a7e92c4))
* **dependencies:** update rust crate handlebars to v4.1.1 ([aba4f44](https://github.com/stencila/stencila/commit/aba4f44a508ff061fab8d0cc0acf2f1b11b62a48))
* **dependencies:** update rust crate jsonschema to v0.12.1 ([06966c9](https://github.com/stencila/stencila/commit/06966c916a68434bc87491c37d58391e261f5c9a))
* **dependencies:** update rust crate neon to v0.9.0 ([897ee88](https://github.com/stencila/stencila/commit/897ee88cee4ca9a712d68a9b293a0bd3165fb490))
* **dependencies:** update rust crate rust-embed to v6 ([ed6f2e9](https://github.com/stencila/stencila/commit/ed6f2e917ccd73db2b5475bc9efd78e81157b739))
* **dependencies:** update rust crate semver to v1.0.4 ([80a1eb1](https://github.com/stencila/stencila/commit/80a1eb1e4c22bf6c95527ceb3e2cc6f70ed7977b))
* **dependencies:** update rust crate serde to v1.0.127 ([d8502a6](https://github.com/stencila/stencila/commit/d8502a6ae6cc3569587ae4e5de929ab14d51534a))
* **dependencies:** update rust crate serde_json to v1.0.66 ([1970155](https://github.com/stencila/stencila/commit/197015547c64feec0e856a3e4366d1a525a845b3))
* **dependencies:** update rust crate which to v4.2.2 ([ca82078](https://github.com/stencila/stencila/commit/ca8207835df29b9895e158a3b90ec534defb6222))
* **Serve:** Update for API change to `rust-embed` ([d108850](https://github.com/stencila/stencila/commit/d108850e2d7797839d0dd589830c7e4fc55ca1be))

# [0.104.0](https://github.com/stencila/stencila/compare/v0.103.0...v0.104.0) (2021-07-30)


### Bug Fixes

* **Documents:** Set previewable flag based on format ([153018a](https://github.com/stencila/stencila/commit/153018aa2da1d11a1c62e7d4f1e5ba165f844a54))
* **Documents:** Set root to null if no content ([472c1e8](https://github.com/stencila/stencila/commit/472c1e8376b5acd47feda7d7540cbc39bba545a7))
* **Menu:** Re-add "Save" menu item to Project windows ([5bf0ffe](https://github.com/stencila/stencila/commit/5bf0ffebf2ce925c2ab35c0557292ec87330f2d6))
* **Previews:** Regenerate Document preview when altering format ([44f3a87](https://github.com/stencila/stencila/commit/44f3a87af4dc8c9820ca13e088de02d5b0f2edc5))
* **Settings:** Fix reloading of chosen syntax from user config store ([4705abf](https://github.com/stencila/stencila/commit/4705abf6234d8dc03e6d420f8573c8670fa919f5))
* **Settings:** Path user config file with any missing default values ([ca8c43a](https://github.com/stencila/stencila/commit/ca8c43a402f5285a4d10d8930f2326f9105f5c8c))


### Features

* **Desktop:** Add ability to create new empty documents ([7deb8b1](https://github.com/stencila/stencila/commit/7deb8b101bb8a1d4eb70e14439b0f31d99b2e93a))
* **Documents:** Add additional Document call IPC handlers to Desktop ([48154e2](https://github.com/stencila/stencila/commit/48154e2a67566d2e53bca17ec8abb53b7cf14080))
* **Editor:** Update internal Document format when changing language ([31168d4](https://github.com/stencila/stencila/commit/31168d42a085bc1921c3a840fa4f73c3128f9ba9))
* **Settings:** Expose editor settings in UI ([50e3d87](https://github.com/stencila/stencila/commit/50e3d8710ab2ccde4ddc798d680ded92c1a2f248))

# [0.103.0](https://github.com/stencila/stencila/compare/v0.102.1...v0.103.0) (2021-07-28)


### Features

* **Documents:** Allow alteration of path and format of a document ([ef420aa](https://github.com/stencila/stencila/commit/ef420aa81c8613e46d22154323c8d382f5f1cf4b))

## [0.102.1](https://github.com/stencila/stencila/compare/v0.102.0...v0.102.1) (2021-07-27)


### Bug Fixes

* **dependencies:** update dependency @reduxjs/toolkit to v1.6.1 ([bfca95c](https://github.com/stencila/stencila/commit/bfca95ce6e19428d3b6cc11ee6bd099d195df15e))
* **dependencies:** update dependency i18next to v20.3.5 ([6dbf329](https://github.com/stencila/stencila/commit/6dbf3299ce1729cc2be98ee13d019038bea7208e))
* **dependencies:** update dependency uuid to v8 ([63cfb77](https://github.com/stencila/stencila/commit/63cfb771b3d5df8f40d1c02a22e117be5d0e188e))

# [0.102.0](https://github.com/stencila/stencila/compare/v0.101.0...v0.102.0) (2021-07-27)


### Features

* **Editor:** Toggle visibility of editor and preview sections ([3ddb7b6](https://github.com/stencila/stencila/commit/3ddb7b6e4bfb544eb972ca798b79db933c98a0f2))
* **Preview:** Add auto-updating document previews ([5ea9e4a](https://github.com/stencila/stencila/commit/5ea9e4a470c12d8a999d8be332a0096b1c656ccf))


### Performance Improvements

* **Preview:** Debounce live document preview generation for better UX ([87dd76d](https://github.com/stencila/stencila/commit/87dd76d432419832735b7bb288355521a8b95076))

# [0.101.0](https://github.com/stencila/stencila/compare/v0.100.0...v0.101.0) (2021-07-27)


### Bug Fixes

* **dependencies:** update rust crate futures to v0.3.16 ([4ff1108](https://github.com/stencila/stencila/commit/4ff1108a29c6582053a9d57f19c344c7fbd8a7e9))
* **dependencies:** update rust crate jsonschema to v0.12.0 ([7033502](https://github.com/stencila/stencila/commit/703350283d9171ff8f69371a0b168b78cdba9729))
* **dependencies:** update rust crate tokio to v1.9.0 ([2333d82](https://github.com/stencila/stencila/commit/2333d82d58f637889cd82469dd8e04051ffb07ca))
* **Plugins:** Necessary changes for upgraded `jsonschema` Rust crate ([80241d4](https://github.com/stencila/stencila/commit/80241d43b59b568e5f1ff15fd03701eeb4877305))


### Features

* **Node.js:** Add functions for managing project sources ([fee45df](https://github.com/stencila/stencila/commit/fee45dff372366431f13796cea87636a903b10b2))
* **Node.js:** Expose `documents.writeAs` function ([07e08e8](https://github.com/stencila/stencila/commit/07e08e8fd25bef9e74562ae35edf28398c00580d))

# [0.100.0](https://github.com/stencila/stencila/compare/v0.99.0...v0.100.0) (2021-07-23)


### Features

* **Desktop:** Print app version in Launcher window ([f3b3d61](https://github.com/stencila/stencila/commit/f3b3d61c5a0492fee3236c7f44d639cf224f58d9))
* **Editor:** Expose settings for toggling line wrapping & line numbers ([a7d2b77](https://github.com/stencila/stencila/commit/a7d2b77bc7ce41cee768b1f97706436ca5006850))

# [0.99.0](https://github.com/stencila/stencila/compare/v0.98.1...v0.99.0) (2021-07-22)


### Bug Fixes

* **Markdown, HTML, Pandoc:** Handle table headers ([adc92a0](https://github.com/stencila/stencila/commit/adc92a0b9bc024c73be203f4569f11d9d64bf891))
* **Pandoc:** Differentiate media type when decoding images ([5013f9a](https://github.com/stencila/stencila/commit/5013f9a7a2e8af1cd5b99ee87182d92d66b4a27c))
* **Pandoc:** Encode code chunk programming language ([fecd60b](https://github.com/stencila/stencila/commit/fecd60bb449569156ce691db707856cd8c96dc8a))
* **Plugins:** Do not overwrite the manifest of the installed version ([4bcaa34](https://github.com/stencila/stencila/commit/4bcaa34dd804d9f91675407e247e285c14def797)), closes [#1050](https://github.com/stencila/stencila/issues/1050)


### Features

* **HTML:** Initial implementation of decoding for tables ([a47a31b](https://github.com/stencila/stencila/commit/a47a31b27305f09c92f5acf6c7409a6307261963))
* **Pandoc:** Add support for encoding to various formats via Pandoc ([75ee4eb](https://github.com/stencila/stencila/commit/75ee4ebe3cb6e13e43c7a17159482a745223bd98))
* **Pandoc:** Encode lists ([18463a4](https://github.com/stencila/stencila/commit/18463a4f05bb2d7a1bda4aa305a63c383b12dba2))
* **Pandoc:** Implement encoding of simple tables ([3dc9e44](https://github.com/stencila/stencila/commit/3dc9e44db80579944bb81056445158fefc90741c))
* **PDF:** Add encoding to PDFs ([b9f83a8](https://github.com/stencila/stencila/commit/b9f83a8fecd423e043b05afd21acb585aae8e6fb))


### Performance Improvements

* **Binaries:** Memoize require calls ([3a1e243](https://github.com/stencila/stencila/commit/3a1e2434a12867fbf0589de8ca3ed65fb0a35ea2))
* **HTML:** Use concat instead of format when encoding lists ([7984768](https://github.com/stencila/stencila/commit/7984768c874a83d32d3bd545c2bc6454a51952a7))

## [0.98.1](https://github.com/stencila/stencila/compare/v0.98.0...v0.98.1) (2021-07-20)


### Bug Fixes

* **Desktop:** Fix periodic failure to open project window ([39e2ccf](https://github.com/stencila/stencila/commit/39e2ccf8e7d0a49e78656650688c247488dab409))
* **Desktop:** Race condition when loading window & calling IPC method ([80f02df](https://github.com/stencila/stencila/commit/80f02dfa5306586610cd2e02eac3ff6f66f44f71))

# [0.98.0](https://github.com/stencila/stencila/compare/v0.97.4...v0.98.0) (2021-07-19)


### Bug Fixes

* **HTML & Markdown:** Support encoding and decoding of quote blocks ([55b3e78](https://github.com/stencila/stencila/commit/55b3e781a12c44c11d14bbf568e5b905ca0b7d88))
* **Markdown:** Decode media object content ([8dc5191](https://github.com/stencila/stencila/commit/8dc51914362e2300bff245e6363cfcfc32443d5f))
* **Markdown:** Differentiate media files; trim code block text; improve subscript parsing ([1be17c4](https://github.com/stencila/stencila/commit/1be17c4aeb0f60bed4e964f6a14a4fee7a90ba73))
* **Markdown:** Fix handling of inline HTML elements ([a385f1d](https://github.com/stencila/stencila/commit/a385f1d18f0bb74b56bb0f215fa420d0efda376b))
* **Markdown:** Improve decoding of YAML frontmatter ([2495384](https://github.com/stencila/stencila/commit/2495384635afb48d5e0135f3b9d8402fa655f3c1))
* **Markdown:** Improve encoding of lists ([4e11257](https://github.com/stencila/stencila/commit/4e112576c435d306454575f02d281c39defb585f))


### Features

* **Elife:** Add eLife article source ([fcd34a5](https://github.com/stencila/stencila/commit/fcd34a5cfbc968c8c34dda4c83d87f21a584fba8))
* **HTML & Markdown:** Support decoding of inline quote nodes ([d87d90b](https://github.com/stencila/stencila/commit/d87d90babb1b5623072490adef8a0ecbd66c231c))
* **Markdown:** Initial implementation of encoding to Markdown ([87bea25](https://github.com/stencila/stencila/commit/87bea251b81c8f603168eac3e5552d8e706e56f0))
* **Sources:** Add project sources and CLI subcommand for managing them ([536aa83](https://github.com/stencila/stencila/commit/536aa83ac011ebb30e730be4374d395d7a32d390))
* **Sources:** Improve matching and naming of project sources ([66f0f48](https://github.com/stencila/stencila/commit/66f0f488bc842ea0d4cbaa23bb28f413e86c2215))
* **Utilities:** Add download function ([7acba07](https://github.com/stencila/stencila/commit/7acba07c5a6fcb53300c07df1cb56886d74ff63d))

## [0.97.4](https://github.com/stencila/stencila/compare/v0.97.3...v0.97.4) (2021-07-16)


### Bug Fixes

* **Types:** Fix CaptureError IPC call type signature ([3bcfff1](https://github.com/stencila/stencila/commit/3bcfff1d5d87762f175b35c48788ca1676b0f9c0))

## [0.97.3](https://github.com/stencila/stencila/compare/v0.97.2...v0.97.3) (2021-07-16)


### Bug Fixes

* **Desktop:** Only remove IPC handlers if no windows require them ([1b39bba](https://github.com/stencila/stencila/commit/1b39bba37cb82f85c314387a55c4d8b5a02439d3))
* **Editor:** Correctly set editor state after previewing media files ([1ed4d8e](https://github.com/stencila/stencila/commit/1ed4d8e198e355fa9a4837a2fc85bb226ef16132))
* **Errors:** Report unhandled errors ([29f9748](https://github.com/stencila/stencila/commit/29f97481b42b2ac4ae138b86cea82d935ac4e8d6))

## [0.97.2](https://github.com/stencila/stencila/compare/v0.97.1...v0.97.2) (2021-07-15)


### Bug Fixes

* **Build:** Statically link lzma-sys crate ([9a54d70](https://github.com/stencila/stencila/commit/9a54d7043078ab2750b97582e32cbd3b871e15cb))
* **Documents:** Watch parent folder; read and update binary files ([72fd25f](https://github.com/stencila/stencila/commit/72fd25f417e9e5741fa20ea0c8fb58bba80f0e0c))
* **Projects:** Canonicalize the main path of a project ([b575478](https://github.com/stencila/stencila/commit/b575478017f8b4bd78c34fb7739c368b95bba306))

## [0.97.1](https://github.com/stencila/stencila/compare/v0.97.0...v0.97.1) (2021-07-15)


### Bug Fixes

* **dependencies:** update dependency @sentry/electron to v2.5.1 ([09204b6](https://github.com/stencila/stencila/commit/09204b6db2c88b2bab0dbd702da61f108496aff1))
* **Documents:** Add `previewable` property to indicate whether preview panel should be opened by default ([9830da3](https://github.com/stencila/stencila/commit/9830da3be8bffc73601d7b3780ee72acd50e80c1))

# [0.97.0](https://github.com/stencila/stencila/compare/v0.96.0...v0.97.0) (2021-07-14)


### Features

* **Desktop:** Highlight project main file in file tree ([26ef357](https://github.com/stencila/stencila/commit/26ef357a388d38ed71e9d92189368fba2b8b5c40))
* **Desktop:** If project has main file, open it on project launch ([705b894](https://github.com/stencila/stencila/commit/705b8944df788f1fdd6b2a364f527e97284f4dd4))
* **Document Tabs:** Adjust position of close icon based on user OS ([45969c0](https://github.com/stencila/stencila/commit/45969c0b240c78f5d2f43d3cefc50ee23b42aae3))
* **Launcher:** Add button for opening Settings window ([84acb95](https://github.com/stencila/stencila/commit/84acb952108d4f161fef0805977e271cbc51c1c0))
* **Launcher:** Refine design of Project Launcher window ([692c4e6](https://github.com/stencila/stencila/commit/692c4e6957a51f51efb01fa8f2c4a03103181cbd))

# [0.96.0](https://github.com/stencila/stencila/compare/v0.95.0...v0.96.0) (2021-07-14)


### Bug Fixes

* **Formats:** Unregistered formats have binary false ([37d13a8](https://github.com/stencila/stencila/commit/37d13a86e07d78028d9ff6305445da645d9a1415))
* **Node.js:** Add message to error types; update all types ([f7f53ff](https://github.com/stencila/stencila/commit/f7f53ffc2321faade200d4bb0daa379a70134cfd))


### Features

* **Desktop:** Surface errors to users as notifications ([04e42df](https://github.com/stencila/stencila/commit/04e42df3489e44e278370181eed728a24eea9049))
* **Formats:** Add a known property to formats ([979c86c](https://github.com/stencila/stencila/commit/979c86c6846b711f207b41fe96967662aa3a35ee))
* **Launcher:** Make project names more prominent ([aeb68fe](https://github.com/stencila/stencila/commit/aeb68fe9c097feb8074f9db97547ad68619a85cf))
* **Node.js:** Add dispatch function to handle RPC calls ([a36d396](https://github.com/stencila/stencila/commit/a36d396c9efd5339fc6454d46492322597dd4dcb))
* **Node.js:** Export dispatch function variants ([06e202b](https://github.com/stencila/stencila/commit/06e202bccbbda10b8b5abcc636c4188c99c6f279))

# [0.95.0](https://github.com/stencila/stencila/compare/v0.94.0...v0.95.0) (2021-07-14)


### Features

* **Coerce:** Implement coerce method ([80bc2c7](https://github.com/stencila/stencila/commit/80bc2c73fef6491d298e3137365b421dc0cafafa))

# [0.94.0](https://github.com/stencila/stencila/compare/v0.93.0...v0.94.0) (2021-07-12)


### Bug Fixes

* **dependencies:** update rust crate handlebars to v4.1.0 ([31e0a11](https://github.com/stencila/stencila/commit/31e0a11c9b98dc2a004ae0317cf14118de8c1ca0))
* **dependencies:** update rust crate termimad to v0.14.0 ([093d15c](https://github.com/stencila/stencila/commit/093d15c20e7a34c6e4780d6482f5535bdb240b28))
* **dependencies:** update rust crate tokio-tungstenite to v0.15.0 ([9d78457](https://github.com/stencila/stencila/commit/9d784578948d27431a1a14c4d84c4b39b1aa3e55))
* **HTML:** Add encoding of authors and their affiliations ([1da7dea](https://github.com/stencila/stencila/commit/1da7dea6e3f666b0de238987e65a7334f30bc792))
* **HTML:** Close name span ([6c28c7a](https://github.com/stencila/stencila/commit/6c28c7a1295e4d2d554a70c9fe1bdb8f6252aa1a))
* **Markdown:** Add parsing of YAML frontmatter ([8716dbd](https://github.com/stencila/stencila/commit/8716dbda07a3c55475d0ffa694984619247566b4))
* **Plain text:** Encode with newlines between blocks ([d57018a](https://github.com/stencila/stencila/commit/d57018a8dc21c3a2e75202fc4e9fee456cbdc02e))
* **Plain text:** Trim whitespace ([7a888ea](https://github.com/stencila/stencila/commit/7a888eaa916da9eec7719205cac58851eff9227c))
* **Reshape:** Add ampersand to separators ([88f561b](https://github.com/stencila/stencila/commit/88f561b77d5a1709294d3eaec8b1e0095e2af8bb))


### Features

* **Reshape:** Add initial implementaion of reshaping ([b52308f](https://github.com/stencila/stencila/commit/b52308f1414f0f969a5025314eb4386733d61734))

# [0.93.0](https://github.com/stencila/stencila/compare/v0.92.1...v0.93.0) (2021-07-08)


### Bug Fixes

* **Dependencies:** Upgrade tokio after cardo audit ([995f6fb](https://github.com/stencila/stencila/commit/995f6fb58bb521297f1030961cf577a63dd58eee))
* **Desktop:** Handle paths with spaces and other percent encoded names ([fb642b6](https://github.com/stencila/stencila/commit/fb642b6b6f218284c21a63145fed3ce02e7b1e12))
* **HTML:** Audio tag can not be self closing ([d785a10](https://github.com/stencila/stencila/commit/d785a1092621c34c0ea77dedd1c1562dba14dff9))
* **HTML:** Do not escape forward slashes in media object src attributes ([6d58513](https://github.com/stencila/stencila/commit/6d58513e89cfe33a54246ef116c89853bef70a9c))
* **HTML:** Only use data-itemscope once during encoding ([be7930b](https://github.com/stencila/stencila/commit/be7930b9c9aa4fe1697c53d67c061213c202b526))
* **HTML:** Reserve h1 for document title ([c7ef80a](https://github.com/stencila/stencila/commit/c7ef80afb4a56f4c145db2bb938f66a877b65b20))
* **Rust:** Upgrade pandoc-types ([5269f7f](https://github.com/stencila/stencila/commit/5269f7fd31153f00972deacd1f584ebc26ae0f57))
* **Serve:** Enclose rewritten path in double quotes ([9e4892e](https://github.com/stencila/stencila/commit/9e4892eaa3766c57945763bdc1289302db451669))


### Features

* **HTML:** Encode article description ([fd35e16](https://github.com/stencila/stencila/commit/fd35e166fb615bf67e4c7e4436d62f900496093b))
* **HTML:** Render list item checkboxes ([f2f93e9](https://github.com/stencila/stencila/commit/f2f93e9fd2884035ba6734009e8908028d28b017))
* **Plain text:** Add encoding to plain text ([74b2442](https://github.com/stencila/stencila/commit/74b2442b51f34c16e4d6caa29491e3adf0979b0f))

## [0.92.1](https://github.com/stencila/stencila/compare/v0.92.0...v0.92.1) (2021-07-07)


### Bug Fixes

* **Desktop:** Account for removal of format type ([2a590be](https://github.com/stencila/stencila/commit/2a590beb728cd5b4974a05ab18db717698208008))

# [0.92.0](https://github.com/stencila/stencila/compare/v0.91.0...v0.92.0) (2021-07-07)


### Bug Fixes

* **DOCX:** Extract media files when decoding ([cbf8c01](https://github.com/stencila/stencila/commit/cbf8c0130b58e6003ef4f77314b3773ed7f1090f))
* **Rust:** Update stencila-schema ([e59d3c5](https://github.com/stencila/stencila/commit/e59d3c5bde75fb051f0aae277c4d4cdd84a1b151))


### Features

* **DOCX & LaTeX:** Add decoding of Microsoft Word and LaTeX via Pandoc ([0b1da91](https://github.com/stencila/stencila/commit/0b1da9116f8fbe2720c8a92a8b048dd1daa31b6a))
* **Formats:** Allow additional extensions for a format ([2c0ae5a](https://github.com/stencila/stencila/commit/2c0ae5aaa67da4276744ace6dc2cf006e66d6528))
* **Markdown:** Decode list item check boxes ([9ff02c5](https://github.com/stencila/stencila/commit/9ff02c540914aaf27544da3ef93352e2fa37acbb))

# [0.91.0](https://github.com/stencila/stencila/compare/v0.90.0...v0.91.0) (2021-07-04)


### Bug Fixes

* **Binaries:** Set permissions in cross OS way ([5b69333](https://github.com/stencila/stencila/commit/5b69333b87541a4d425a1ffab07deb4280e671ca))
* **dependencies:** update docusaurus monorepo to v2.0.0-beta.3 ([8425878](https://github.com/stencila/stencila/commit/8425878177c5de62b21cc8cf35df3317cd08663c))
* **dependencies:** update rust crate structopt to v0.3.22 ([f66b84a](https://github.com/stencila/stencila/commit/f66b84a025b5b7bda131ad008dcda84bc770e04a))
* **dependencies:** update rust crate termimad to v0.13.0 ([caa1be4](https://github.com/stencila/stencila/commit/caa1be42ea132fa78a36feb2101a651163223c12))
* **dependencies:** update rust crate thiserror to v1.0.26 ([c3f36b1](https://github.com/stencila/stencila/commit/c3f36b1ecb0576a290c4a8edd7d618ced1f94c06))
* **dependencies:** update rust crate tokio to v1.8.0 ([bafa3f0](https://github.com/stencila/stencila/commit/bafa3f0e6ff6f233398b6255705716a3c2001b34))
* **dependencies:** update rust crate validator to v0.14.0 ([95567c4](https://github.com/stencila/stencila/commit/95567c44f3f31b8470e8530103d979a2380d3d5f))


### Features

* **Binaries:** Add binaries module for locating, running and installing  third party binaries ([83d390c](https://github.com/stencila/stencila/commit/83d390c950fab75fc63f391e3fcac3a383abd7d9))
* **Binaries:** Add configuration option to enable, or not, automatic installs; add require function ([e2cd4eb](https://github.com/stencila/stencila/commit/e2cd4eb8a33bec8ffa29be662ebd30f0744eddb9))
* **Binaries:** Add installation for Python ([98b5bdf](https://github.com/stencila/stencila/commit/98b5bdf916c72090eea99e244197777e00e79175))
* **Binaries:** Add uninstall command ([4069af3](https://github.com/stencila/stencila/commit/4069af37c332757a5188809d13ac97dd020a89dc))

# [0.90.0](https://github.com/stencila/stencila/compare/v0.89.1...v0.90.0) (2021-07-02)


### Bug Fixes

* **Decode Markdown:** Handle soft breaks and clean code ([128ef58](https://github.com/stencila/stencila/commit/128ef58bbdf44fe5091c3ec529673492e541af0c))
* **Dependencies:** Pin funty ([1705859](https://github.com/stencila/stencila/commit/17058592469267be09c30124b2b75ce995e2930c))
* **Dependencies:** Upgrade to nom to avoid funty issue ([60252e8](https://github.com/stencila/stencila/commit/60252e885bc3b3c22ac1211c944be5dd3d7067bc))
* **Documents:** Do not bubble up errors from from update mthod ([f8e55be](https://github.com/stencila/stencila/commit/f8e55be0d011b0fa4f4b173085cbb6d3880bf29a))
* **HTML:** Always decode list ordering ([7859082](https://github.com/stencila/stencila/commit/78590821f974dc0ad9c43ce6bd745e12eeb4f100))
* **HTML:** Decode to CodeBlock ([ac6b7a2](https://github.com/stencila/stencila/commit/ac6b7a26b3f88171fce6e642a9ba78073a3382da))
* **HTML:** Escape attributes for media objects ([964e63d](https://github.com/stencila/stencila/commit/964e63def26b97a53b37b151724d7b9fada7bca6))
* **HTML:** Escape attributes when encoding ([adc8f5f](https://github.com/stencila/stencila/commit/adc8f5fa0053e3dc336a8fc329651c0650f43e60))
* **HTML:** Handle inline list item content ([d96d4ed](https://github.com/stencila/stencila/commit/d96d4edc703552184258c066859db78ace298093))
* **HTML:** Ignore empty text when decoding ([92dbbd6](https://github.com/stencila/stencila/commit/92dbbd61229f503fb224f6ff83221966496a8dde))
* **Markdown citations:** Allow for varying spaces around separator ([ac948b4](https://github.com/stencila/stencila/commit/ac948b4da2dd95505cdb0c4466ebc3e33f9300d8))
* **Markdown citations:** Do not consume @ character ([c47540c](https://github.com/stencila/stencila/commit/c47540c239c12e472c6c9631ec91907e8d410770))
* **Markdown code blocks:** Fix decoding ([b87af96](https://github.com/stencila/stencila/commit/b87af96faa7d3ab0e54e8cb0fda9118c901d90e5))
* **Markdown links:** Handle no title correctly ([0a5d56b](https://github.com/stencila/stencila/commit/0a5d56bf78cce9055d19e268cd697eb0fc6fbb73))


### Features

* **Arkdown:** Add decoding of tables ([d9d6f17](https://github.com/stencila/stencila/commit/d9d6f172eeacfe3a934085dcfc6fbced1a4ea431))
* **CLI:** Add `convert` command ([4a1006c](https://github.com/stencila/stencila/commit/4a1006c12f5f7ca132362a8bdfbdba6b56a6efc2))
* **Decode Markdown:** Handle inline content extensions e.g. math, citations ([78ba852](https://github.com/stencila/stencila/commit/78ba8521912ea961d9fdcdb41ca721e5f434fbec))
* **HTML:** Add decoding of audio and video elements ([a42e66b](https://github.com/stencila/stencila/commit/a42e66bef26fec2584e57a695732d3d9857c93b5))
* **HTML:** Add decoding of code blocks and fragments ([14ec9f4](https://github.com/stencila/stencila/commit/14ec9f4c90bd17e95c865c9090f40d91ec91df1d))
* **HTML:** Add decoding of headings ([3055c85](https://github.com/stencila/stencila/commit/3055c8592d9c0246cd7b40cff4b65a02777e6352))
* **HTML:** Add decoding of inline nodes ([a3a1869](https://github.com/stencila/stencila/commit/a3a1869a640a0ef21179cc9e22200363c262911d))
* **HTML:** Add decoding of links ([be2f19d](https://github.com/stencila/stencila/commit/be2f19d473a0aef2a397ef57d7d47eefdd4b1f01))
* **HTML:** Add decoding of lists ([ace5a5d](https://github.com/stencila/stencila/commit/ace5a5d1e7ccda4ed95465ba8e0fd5df22dc8a7c))
* **HTML:** Add decoding of thematic breaks ([be054df](https://github.com/stencila/stencila/commit/be054dfb57c204309b556bd8988e4845bd5f03b8))
* **Markdown:** Add decoding of images ([a9cc803](https://github.com/stencila/stencila/commit/a9cc8035875fcaebe4a8d8522611a1debf2acf54))
* **Markdown:** Add decoding of lists ([e750a77](https://github.com/stencila/stencila/commit/e750a77d345749b49645e338a245e6f6a7b8dc6c))
* **Markdown:** Add decoding of quote blocks ([d03105b](https://github.com/stencila/stencila/commit/d03105b9b11ea61071a1f8cb7f9b431b876ef774))
* **Markdown:** Decode HTML within Markdown ([15df781](https://github.com/stencila/stencila/commit/15df781b4220ebe43785a1aacc79f04e73b45016))

## [0.89.1](https://github.com/stencila/stencila/compare/v0.89.0...v0.89.1) (2021-06-30)


### Bug Fixes

* **Desktop:** Inline env variables when building Renderer files ([f06b73d](https://github.com/stencila/stencila/commit/f06b73dc3d2b66314523c7287bd32c8fb7100d22))

# [0.89.0](https://github.com/stencila/stencila/compare/v0.88.2...v0.89.0) (2021-06-30)


### Features

* **Desktop:** Add prompt to auto-updating the Desktop client ([6f30c83](https://github.com/stencila/stencila/commit/6f30c8309dd204adb21431cf1403b1924ebf95f2)), closes [#933](https://github.com/stencila/stencila/issues/933)

## [0.88.2](https://github.com/stencila/stencila/compare/v0.88.1...v0.88.2) (2021-06-30)


### Bug Fixes

* **Release:** Enable notarization for MacOS ([28decee](https://github.com/stencila/stencila/commit/28decee90b974a95cbabf816f266ebeb49aab288))
* **Release:** Set the exe config option under Windows ([99d7ffe](https://github.com/stencila/stencila/commit/99d7ffec1c3360891d291e1e745a8800dd809047))

## [0.88.1](https://github.com/stencila/stencila/compare/v0.88.0...v0.88.1) (2021-06-30)


### Bug Fixes

* **CLI:** Enable ANSII support on Windows ([9b076e9](https://github.com/stencila/stencila/commit/9b076e9e7371793f3f13ab57224ab82992158323))

# [0.88.0](https://github.com/stencila/stencila/compare/v0.87.4...v0.88.0) (2021-06-29)


### Bug Fixes

* **Preview:** Add horizontal padding to preview panel ([65532a5](https://github.com/stencila/stencila/commit/65532a581d6c32cdcd8f9d4e5cbee5f7479665f7))


### Features

* **Desktop:** Harden security based on best practices ([a210883](https://github.com/stencila/stencila/commit/a210883884c92851c2f5c0340756729c93aa00d2))
* **Desktop:** Keep document history for each document ([77fcd7d](https://github.com/stencila/stencila/commit/77fcd7dcaf1210c5849ec895c2d5e030d5665e81))

## [0.87.4](https://github.com/stencila/stencila/compare/v0.87.3...v0.87.4) (2021-06-27)


### Bug Fixes

* **dependencies:** update docusaurus monorepo to v2.0.0-beta.2 ([f108c56](https://github.com/stencila/stencila/commit/f108c5669ad01a482f176ff63977688ce1178c5c))
* **dependencies:** update rust crate reqwest to v0.11.4 ([6b048ef](https://github.com/stencila/stencila/commit/6b048efe564062568cd61987478ac8ef85646ad1))
* **dependencies:** update rust crate termimad to v0.12.1 ([6bba6d6](https://github.com/stencila/stencila/commit/6bba6d6ae628678ca513484ee070cf10ed7ad820))
* **dependencies:** update rust crate tracing-subscriber to v0.2.19 ([94d93f4](https://github.com/stencila/stencila/commit/94d93f4be9e011e095eb800b447edcbe6cbe818b))

## [0.87.3](https://github.com/stencila/stencila/compare/v0.87.2...v0.87.3) (2021-06-24)


### Bug Fixes

* **Desktop:** Fix error reporting integration ([b184490](https://github.com/stencila/stencila/commit/b184490df7d2f9e9523c16ddb6dc55ca824671f1))
* **Desktop:** Fix loading of SVG assets over custom app protocol ([375d8c3](https://github.com/stencila/stencila/commit/375d8c366513219458c0780ed8821ffcbf012e60))

## [0.87.2](https://github.com/stencila/stencila/compare/v0.87.1...v0.87.2) (2021-06-21)


### Bug Fixes

* **dependencies:** update dependency @stencila/encoda to v0.117.1 ([faa1f52](https://github.com/stencila/stencila/commit/faa1f52cc235e5db272ce2620669b05a39c34bf5))
* **Deps:** Pin all Rust dependencies for more reproducible builds ([bcc3f0c](https://github.com/stencila/stencila/commit/bcc3f0cd18d5472e363efc9796e51bb23bcf832e))
* **Rust:** Upgrade dependencies ([1587395](https://github.com/stencila/stencila/commit/1587395a8c229b8339ffb914750683b754bba8c5))

## [0.87.1](https://github.com/stencila/stencila/compare/v0.87.0...v0.87.1) (2021-06-21)


### Bug Fixes

* **dependencies:** update dependency @sentry/electron to v2.5.0 ([230cb52](https://github.com/stencila/stencila/commit/230cb522ad09472ba667ec017ba5a45a69bd8d3d))
* **dependencies:** update dependency i18next to v20.3.2 ([8e3b5d6](https://github.com/stencila/stencila/commit/8e3b5d675d424faebaa360827ccda4d743b411ec))

# [0.87.0](https://github.com/stencila/stencila/compare/v0.86.1...v0.87.0) (2021-06-20)


### Bug Fixes

* **dependencies:** update docusaurus monorepo to v2.0.0-beta.1 ([683a11b](https://github.com/stencila/stencila/commit/683a11b6dd155da2d865808689fd1a9540acfb57))
* **dependencies:** update rust crate handlebars to 4.0.1 ([5c62381](https://github.com/stencila/stencila/commit/5c6238134e0cb53e5aa65f8818878bed7199e916))
* **dependencies:** update rust crate jsonschema to 0.11.0 ([733c133](https://github.com/stencila/stencila/commit/733c1335a90b0d692279c094b87bdc2da26ee80f))
* **dependencies:** update rust crate rand to 0.8.4 ([3e63c06](https://github.com/stencila/stencila/commit/3e63c06ffc6b92bbff826173c7fbac58cd965296))
* **dependencies:** update rust crate serde_with to 1.9.4 ([994a00a](https://github.com/stencila/stencila/commit/994a00a86c4a19b58c6b32096c820e62c5ff2f80))
* **Encode HTML:** Create content for Cite nodes as needed ([d60862e](https://github.com/stencila/stencila/commit/d60862e264f9645eb9d940e870ea538ff11da78d))


### Features

* **CLI:** Add serve command ([5faeb3b](https://github.com/stencila/stencila/commit/5faeb3b98cdd49a8a4a2d726254526b9daeb6c86))

## [0.86.1](https://github.com/stencila/stencila/compare/v0.86.0...v0.86.1) (2021-06-17)


### Bug Fixes

* **Build:** Fix loading of manifest.json in production builds ([69a0bcd](https://github.com/stencila/stencila/commit/69a0bcd22b4776eb168c9b6e3c88a62418d31cc0))
* **Desktop:** Expose tab closing shortcuts on all platforms ([96c6554](https://github.com/stencila/stencila/commit/96c65541160dcd865f4c8282b21eecead5a6681b))
* **File list:** Add keys to items to provide stable identity ([7880374](https://github.com/stencila/stencila/commit/7880374ac38a0c8b9ed684d9e5f877d7bb12c551))

# [0.86.0](https://github.com/stencila/stencila/compare/v0.85.1...v0.86.0) (2021-06-17)


### Bug Fixes

* **Documents:** Add HTML and  `unregistered` formats ([c9c5f9a](https://github.com/stencila/stencila/commit/c9c5f9a6773e6ed5c8c0ef6a1f4a0b1155a65197))
* **Documents:** End watcher thread properly; consistency with `ProjectHandler` ([9eb7ff8](https://github.com/stencila/stencila/commit/9eb7ff8d8a71587df1e0c9f4dabf4b2f9fc91db9))
* **Logging:** Only include log entries from this crate ([e5c0347](https://github.com/stencila/stencila/commit/e5c034733832c2207711dad248413c8b66956d0a))
* **Projects:** Make projects async to avoid try_lock ([fdb464c](https://github.com/stencila/stencila/commit/fdb464c609cfe4b1d011aa769c8025bf79bd3969))


### Features

* **Files:** Give directories their own format ([4cb509e](https://github.com/stencila/stencila/commit/4cb509ecd74ed7d717a4d31c70bf31b35ed496d3))
* **Projects:** Add project events, published when project is updated ([d4be122](https://github.com/stencila/stencila/commit/d4be122bc253987ed6d364ad7547d1ccf70541c6))
* **Projects:** Update properties when project.json changes ([49b2e9c](https://github.com/stencila/stencila/commit/49b2e9c451e17c1afe6740413ef50738ec7270c7))

## [0.85.1](https://github.com/stencila/stencila/compare/v0.85.0...v0.85.1) (2021-06-16)


### Bug Fixes

* **dependencies:** update dependency @stencila/brand to v0.7.1 ([0eab022](https://github.com/stencila/stencila/commit/0eab022296c7fc4e4a5559ad300faaedd4c5b8d8))

# [0.85.0](https://github.com/stencila/stencila/compare/v0.84.0...v0.85.0) (2021-06-15)


### Bug Fixes

* **Desktop:** Allowing loading images using 'local:' protocol ([51cd9e4](https://github.com/stencila/stencila/commit/51cd9e48476b582e33c4ad2ca54a82fdbc58e8a0))


### Features

* **Desktop:** Add shortcut for opening project launcher ([03d8137](https://github.com/stencila/stencila/commit/03d81376a9e4240aa5d93e2c50e1fda8c8e2e79e))

# [0.84.0](https://github.com/stencila/stencila/compare/v0.83.0...v0.84.0) (2021-06-15)


### Features

* **Desktop:** Add basic support styling previews with project themes ([d2e06d8](https://github.com/stencila/stencila/commit/d2e06d81fcf6305fdafe023b763185e6dd414962))
* **Desktop:** Only show editor panel for editable documents ([725bb46](https://github.com/stencila/stencila/commit/725bb46e9a0cc958dcaae561418aec7da7124c09))

# [0.83.0](https://github.com/stencila/stencila/compare/v0.82.0...v0.83.0) (2021-06-15)


### Bug Fixes

* **dependencies:** update docusaurus monorepo to v2.0.0-beta.0 ([1357707](https://github.com/stencila/stencila/commit/1357707e80d6c4e91259b42dbef6bd816df23c4d))
* **HTML:** Add controls attribute to audio and video elements ([2543750](https://github.com/stencila/stencila/commit/25437504085484e19ca439255d5eedf31c9d6379))


### Features

* **Formats:** Add preview property ([b885e8d](https://github.com/stencila/stencila/commit/b885e8da0c12c40323d5c9f65eec9b9bd02db008))

# [0.82.0](https://github.com/stencila/stencila/compare/v0.81.0...v0.82.0) (2021-06-15)


### Features

* **Telemetry:** Add telemetry module ([9c04444](https://github.com/stencila/stencila/commit/9c0444454cffc39a526c1bd7f3798630be0aa45f))

# [0.81.0](https://github.com/stencila/stencila/compare/v0.80.1...v0.81.0) (2021-06-14)


### Bug Fixes

* **dependencies:** update rust crate ignore to 0.4.18 ([7cde18c](https://github.com/stencila/stencila/commit/7cde18c3a3275e54b500049b7e25c26160c2097a))
* **dependencies:** update rust crate linya to 0.2.1 ([a99911f](https://github.com/stencila/stencila/commit/a99911f5687e822e9c34817946d1bf4790bf6ab1))
* **dependencies:** update rust crate once_cell to 1.8.0 ([6ecafdb](https://github.com/stencila/stencila/commit/6ecafdb75f904b48f5c5e9ede92b2be7b4f380b7))
* **dependencies:** update rust crate serde_with to 1.9.2 ([7e805c7](https://github.com/stencila/stencila/commit/7e805c7428650b9e8df179e685d32301a99c447d))
* **HTML:** Escape strings ([e17d0a3](https://github.com/stencila/stencila/commit/e17d0a394a09fe5c4d99d46c9746a7b757c8807c))
* **HTML:** Remove backslash from Cite ([024eaf3](https://github.com/stencila/stencila/commit/024eaf3d1ded21f206e882d86985f0c379f38a47))
* **Open:** Open project or document in browser ([705c8d8](https://github.com/stencila/stencila/commit/705c8d8641f56c5b07cb847ef86b20e0baed6feb))
* **Serve:** Serve local assets ([70a95ff](https://github.com/stencila/stencila/commit/70a95ff3770e2c47d490ab5632a45802baeeefac))


### Features

* **CLI:** Add close command ([1aa4365](https://github.com/stencila/stencila/commit/1aa43653d9d44fe0ae9c8db2c7edc0d6daa77c90))
* **CLI:** Add show command ([7507118](https://github.com/stencila/stencila/commit/75071186220cc8e7238725477dcce7779c7584c4))
* **Rust:** Allow a document to be closed by path ([b6e6819](https://github.com/stencila/stencila/commit/b6e6819a11de26f15dd6b6601c7fc7cd861485be))

## [0.80.1](https://github.com/stencila/stencila/compare/v0.80.0...v0.80.1) (2021-06-11)


### Bug Fixes

* **Onboarding:** Fix bug preventing progressing to next steps ([27c4711](https://github.com/stencila/stencila/commit/27c471150ea51a3416feabfd0d69a46acadde3e7))

# [0.80.0](https://github.com/stencila/stencila/compare/v0.79.0...v0.80.0) (2021-06-11)


### Bug Fixes

* **Desktop:** Add protocol for secure access to media files ([98b5877](https://github.com/stencila/stencila/commit/98b58770bd8562fe10d14c66a27847c9169ad194))
* **Documents:** Ignore midifications after writes ([21f8fd0](https://github.com/stencila/stencila/commit/21f8fd0f33e3a9e52bc19e051d6ca523278f276d))
* **Documents:** Reinstate document watching ([209e051](https://github.com/stencila/stencila/commit/209e051cfdd66762d2bb73d15707de35495106c1))
* **Documents:** Restrict links to the project directory ([4c81020](https://github.com/stencila/stencila/commit/4c81020356ccf9a725537c57cd4aa8507574e0b2))


### Features

* **Documents:** Add ability to query documents using JSON Pointer or JMESPath ([40e7158](https://github.com/stencila/stencila/commit/40e7158f7511e2ef961667eeda2ed0dbeae54ce2))
* **Documents:** Add compile method ([fb06a21](https://github.com/stencila/stencila/commit/fb06a211e0c069bd3b4175d63deaf3b76fdbc877))
* **Documents:** Allow media objects to be opended as documents ([ffadd64](https://github.com/stencila/stencila/commit/ffadd646f31b60c2a8c843952a29ea4c0f87a9a1))
* **Node.js:** Expose `DocumentFormat` type and map ([a4b9ab6](https://github.com/stencila/stencila/commit/a4b9ab6bab6aec173b866414e1e23b51be10cf1b))


### Performance Improvements

* **Rust:** Use crossbeam-channel where possible ([67df93d](https://github.com/stencila/stencila/commit/67df93d5ef9d77d86e0df81dd547d90b3a954dcd))

# [0.79.0](https://github.com/stencila/stencila/compare/v0.78.1...v0.79.0) (2021-06-10)


### Features

* **Desktop:** Add keyboard shortcut for closing active tab ([fa09b54](https://github.com/stencila/stencila/commit/fa09b540f20c936bc47f78694b1392dc6d76ce9f))

## [0.78.1](https://github.com/stencila/stencila/compare/v0.78.0...v0.78.1) (2021-06-10)


### Bug Fixes

* **Desktop:** Fix issues when trying to register duplicate IPC handlers ([1504b37](https://github.com/stencila/stencila/commit/1504b373528846f374fcfae10876451effa981f4))
* **Desktop:** Make first launch experience work across platforms ([af5cca8](https://github.com/stencila/stencila/commit/af5cca8910ee420e436fa74e107f21ffcc9b6e48))

# [0.78.0](https://github.com/stencila/stencila/compare/v0.77.1...v0.78.0) (2021-06-10)


### Features

* **Custom errors:** Define custom error types and publish them under the "errors" topic ([d0c6978](https://github.com/stencila/stencila/commit/d0c69782b1deea79ad3e23f59dc6a552da947df7))

## [0.77.1](https://github.com/stencila/stencila/compare/v0.77.0...v0.77.1) (2021-06-09)


### Bug Fixes

* **Desktop:** Fix mismatched package version failing builds ([30aa48b](https://github.com/stencila/stencila/commit/30aa48b85ec6b23070aa744ff12679def19f9308))

# [0.77.0](https://github.com/stencila/stencila/compare/v0.76.0...v0.77.0) (2021-06-09)


### Bug Fixes

* **Desktop:** Clean up document event listeners to avoid memory leaks ([13bd3c1](https://github.com/stencila/stencila/commit/13bd3c1f2a40e6e7d098f1911940662837e66fe5))
* **Preview:** Fix scrolling of preview pane contents ([7fcf7eb](https://github.com/stencila/stencila/commit/7fcf7eb4e819a77ceef2943cbee373c2b9131076))


### Features

* **Desktop:** Add first-launch onboarding flow ([1afa693](https://github.com/stencila/stencila/commit/1afa6939dfc62fd81f3db1b4bbe4f0bd087d9280))

# [0.76.0](https://github.com/stencila/stencila/compare/v0.75.0...v0.76.0) (2021-06-08)


### Bug Fixes

* **Desktop:** Get and use  preview when changing document ([daeac8d](https://github.com/stencila/stencila/commit/daeac8dd0398bb4d3bd068436466879678a521ba))
* **Desktop:** Unsubscribe from document when component is disconnected ([51d181c](https://github.com/stencila/stencila/commit/51d181c2f70f47564ba6724692950d57ed2b300c))
* **Documents:** Complete implementation of dump method ([b672a95](https://github.com/stencila/stencila/commit/b672a956036f76a5ca6141da7eeabbdac163bea4))


### Features

* **Rust:** Internally encode nodes to HTML ([de11fc9](https://github.com/stencila/stencila/commit/de11fc927a442f806d69c5e0b83592a5d624f6e3))

# [0.75.0](https://github.com/stencila/stencila/compare/v0.74.0...v0.75.0) (2021-06-07)


### Bug Fixes

* **dependencies:** update rust crate neon to 0.8.3 ([c3ee1ab](https://github.com/stencila/stencila/commit/c3ee1abb83bc8384355c35bec14dac612f1602b2))
* **dependencies:** update rust crate semver to 1.0.3 ([74ac76b](https://github.com/stencila/stencila/commit/74ac76b11202c7fcd39356e384aaa508d74db83c))
* **dependencies:** update rust crate strum to 0.21 ([fd1d2ca](https://github.com/stencila/stencila/commit/fd1d2ca5b4023ec334e3a2a6e64168e0d4149810))
* **dependencies:** update rust crate strum_macros to 0.21.1 ([546bb42](https://github.com/stencila/stencila/commit/546bb42b28def3042b211bed317215fd4a22f37a))
* **dependencies:** update rust crate termimad to 0.11.1 ([74b40f6](https://github.com/stencila/stencila/commit/74b40f6c75444ce32253ea4da5a1e3789dcf8935))
* **Dependencies:** Upgrade Stencila Schema ([c58c1b2](https://github.com/stencila/stencila/commit/c58c1b261e62d04473763ebafc62f87a878dfbf7))
* **Desktop:** NPM audit fix ([0405553](https://github.com/stencila/stencila/commit/0405553447156a2cefe150b754dff7674ceb8656))
* **Rust:** Improve error message when no matching document ([40b28cd](https://github.com/stencila/stencila/commit/40b28cdb62a4f444c4b77729bf2941ed466f57fa))
* **Tabs:** Add visual feedback when hovering over tabs ([d8f67ee](https://github.com/stencila/stencila/commit/d8f67eedbaf2e922884e0fac4b91a44b01d1f071))


### Features

* **Desktop:** Allow resizing panes using entire height of right border ([c078a91](https://github.com/stencila/stencila/commit/c078a913c9100a82bd74c3ea2f5abfa34a2e292d))
* **Node.js:** Add separate get function ([d75e684](https://github.com/stencila/stencila/commit/d75e684ab738b8ff8d27c4416be080dae97ce363))

# [0.74.0](https://github.com/stencila/stencila/compare/v0.73.0...v0.74.0) (2021-06-03)


### Bug Fixes

* **dependencies:** update rust crate semver to v1 ([05457ac](https://github.com/stencila/stencila/commit/05457ac653ae2d2dc01fc407e33510936cb15f80))
* **Plugins:** Adjust for upgrade to semver v1 ([15e0112](https://github.com/stencila/stencila/commit/15e011220e224b8ff8938caf7c04cc9881ea9d2b))
* **Plugins:** Ensure that not using an empty string for current version ([ad59c16](https://github.com/stencila/stencila/commit/ad59c168ee6e8cfe00884aa4b761609c4577641b))
* **Rust:** Upgrade Stencila Schema version ([7fa221e](https://github.com/stencila/stencila/commit/7fa221e960b1dd301a7f23058c20778afe82994f))


### Features

* **Documents:** Add function to create a new empty document ([1dbce29](https://github.com/stencila/stencila/commit/1dbce2931c61b2ee5d923fcfb213e598a9d9be50))

# [0.73.0](https://github.com/stencila/stencila/compare/v0.72.0...v0.73.0) (2021-06-03)


### Bug Fixes

* **Desktop:** Send IPC events only to relevant project windows ([ae1e8fe](https://github.com/stencila/stencila/commit/ae1e8fec447ad22d80f65b422e287eb8ca35093f))


### Features

* **Desktop:** Add ability to open project folder from menu item ([51f1730](https://github.com/stencila/stencila/commit/51f1730a510d0403e891ffd068c46c0bb776a2f6))

# [0.72.0](https://github.com/stencila/stencila/compare/v0.71.0...v0.72.0) (2021-06-01)


### Bug Fixes

* **Desktop:** Improve usability and legibility of tab close icon ([f47b582](https://github.com/stencila/stencila/commit/f47b582c62c9bc2188703c4684cc528bdac6989d))
* **Tabs:** Fix width distribution of document tabs ([4dcaedb](https://github.com/stencila/stencila/commit/4dcaedbd92ff5643bb178bce2d453ed79038161a))
* **Tabs:** Improve visibility of active document tab ([f788409](https://github.com/stencila/stencila/commit/f78840991efcc38e47de890278308af448f46822))


### Features

* **Desktop:** Support saving document changes to disk ([ea76aec](https://github.com/stencila/stencila/commit/ea76aecbab3dcac0d30a0363eb0d9689d2d6c85e))

# [0.71.0](https://github.com/stencila/stencila/compare/v0.70.0...v0.71.0) (2021-05-31)


### Bug Fixes

* **CLI:** Don't show projects in traces ([3ab04c6](https://github.com/stencila/stencila/commit/3ab04c689c6263f07679a87ee56660cc258ea13f))
* **dependencies:** update rust crate handlebars to v4 ([a2cb4c2](https://github.com/stencila/stencila/commit/a2cb4c2728fb4747b82f6614e3bfcfc30ad1283a))
* **dependencies:** update rust crate linya to 0.2.0 ([800ae2a](https://github.com/stencila/stencila/commit/800ae2a513b8c0aca4f092fc91fda607f0babf4d))
* **dependencies:** update rust crate stencila-schema to 1.7.2 ([9acd4f4](https://github.com/stencila/stencila/commit/9acd4f4c580a1f908419370d11226deee49e73a3))
* **dependencies:** update rust crate termimad to 0.10.3 ([9d8ea01](https://github.com/stencila/stencila/commit/9d8ea01ef941a2ba946c0197675ed572e3fd25af))
* **dependencies:** update rust crate tokio to 1.6.1 ([a85a67c](https://github.com/stencila/stencila/commit/a85a67c07b6f1669628a0a633ff12cc73818b738))
* **Documents:** Publish encoded event from load; fix Node.js test ([5e0c888](https://github.com/stencila/stencila/commit/5e0c888b9f767f1bfb6d46741e351a376f5a360b))
* **Plugins:** Error on bad status and log as warning ([d69283d](https://github.com/stencila/stencila/commit/d69283d1212740990b31fda84fb30aaca865175c))
* **Project files:** Refresh name and format and remove old path from parent when renaming a file or folder ([69546e3](https://github.com/stencila/stencila/commit/69546e3395df26568477a828a5e1d3fa5ace3d6f))


### Features

* **Plugins:** Delegate method calls to plugins ([2203914](https://github.com/stencila/stencila/commit/22039141e8ffa51bc6764188c1d7ef874c6d406a))
* **Plugins:** Plugin clients for Javascript plugins (installed and linked) ([a4d2a83](https://github.com/stencila/stencila/commit/a4d2a830de1cdc13d144e7c5730039a0882fcecd))

# [0.70.0](https://github.com/stencila/stencila/compare/v0.69.0...v0.70.0) (2021-05-28)


### Bug Fixes

* **Sidebar:** Fix spacing around file tree ([26d76af](https://github.com/stencila/stencila/commit/26d76afeade9056d521d43af78bca4c598694a81))


### Features

* **Desktop:** Open files in separate tabs ([7ff3114](https://github.com/stencila/stencila/commit/7ff31149a6de2b3f6f71177b33ee8dee27d13175))

# [0.69.0](https://github.com/stencila/stencila/compare/v0.68.0...v0.69.0) (2021-05-28)


### Bug Fixes

* **Desktop:** Update editor contents when file changes on disk ([6f1cdd4](https://github.com/stencila/stencila/commit/6f1cdd41e3bc837250d83bcbdd1bfc8b5cf97950))
* **Documents:** Use CreativeWorkTypes for root ([91592ff](https://github.com/stencila/stencila/commit/91592ff4d511d37144c0e5019cbcbdf5fb6e9b3c))
* **Rust:** Preserve order on JSON maps ([7eaff66](https://github.com/stencila/stencila/commit/7eaff6665cb106d89c488e5ca45b5fd0be589c92))
* **Rust:** Upgrade Schema version ([301548c](https://github.com/stencila/stencila/commit/301548c65acf109fa2193adc2486767e783f78d8))
* **Serve:** Check early that path is in current working directory ([9385f44](https://github.com/stencila/stencila/commit/9385f44d38136d938a107fbec2c291284041dc47))
* **Serving:** Serve unknown file types as raw ([7d4e73c](https://github.com/stencila/stencila/commit/7d4e73ceff15c1a1120ed935c723e497c235cf93))
* **Viewer:** Fallback URLs ([331b394](https://github.com/stencila/stencila/commit/331b394fb433ca346e249929601290bbab299fac))
* **Viewer:** Implement more article content components ([ac66ec5](https://github.com/stencila/stencila/commit/ac66ec506c4f295c2a7d62ea9abe3b31f3ae8eb7))
* **Viewer:** Use correct itemtypes ([968bbae](https://github.com/stencila/stencila/commit/968bbae134ea13aabc70515c5fe031d890c6060e))


### Features

* **CLI:** Open viewer for documents ([a9bfa90](https://github.com/stencila/stencila/commit/a9bfa90fc996e58d89e5d95c1e117a6f80bb24b6))
* **Desktop:** Add collapsible folders to the file tree sidebar ([8a16343](https://github.com/stencila/stencila/commit/8a163431d6022359db53ffb72c6578f97dc560ae))
* **Plugins:** Add Encoda to plugin registry ([2ebe178](https://github.com/stencila/stencila/commit/2ebe178b8109c439c38c39dfa0abdfd399b53b0c))
* **Viewer:** Add theme switcher ([49e492b](https://github.com/stencila/stencila/commit/49e492b27d66fcb1832faf552b4bff4c8b4ad0ac))
* **Viewer:** Inital version of document viewer ([cec8d78](https://github.com/stencila/stencila/commit/cec8d7807e22da238c26ba0ac6a3c6ce273befc9))

# [0.68.0](https://github.com/stencila/stencila/compare/v0.67.1...v0.68.0) (2021-05-23)


### Bug Fixes

* **dependencies:** update dependency i18next to v20.3.0 ([f97f78f](https://github.com/stencila/stencila/commit/f97f78f808d48d9886f7c9a028557eb8aca9ba18))
* **dependencies:** update rust crate neon to 0.8.2 ([be11c89](https://github.com/stencila/stencila/commit/be11c89f074c7dfc7f452181f568afc6d94ce1a1))
* **dependencies:** update rust crate rustyline to 8.2.0 ([168d060](https://github.com/stencila/stencila/commit/168d06027554e8f2e0a6afa73d3a74b3c5b18601))
* **dependencies:** update rust crate thiserror to 1.0.25 ([8858729](https://github.com/stencila/stencila/commit/88587293b831c2d177638e45faccea23966cb116))
* **Documents:** Make document path required; create temp path for new docs ([a8e8a4d](https://github.com/stencila/stencila/commit/a8e8a4d503031b9530e9796de1fbc4d81bb0ff61))
* **Documents:** Pluralize topic as for projects ([457d82e](https://github.com/stencila/stencila/commit/457d82e09bc78a40cd43f0da827f47e1c78e4b43))
* **Documents:** Use stencila-schema ([d379615](https://github.com/stencila/stencila/commit/d3796152970646a6e2cd3056132a91089aefd420))
* **Node.js:** Improve document type ([1c0ea25](https://github.com/stencila/stencila/commit/1c0ea250ba03fb2c87092e73ff8dbd375e84c486))
* **Projects:** Generate type for file events ([ee4e69e](https://github.com/stencila/stencila/commit/ee4e69e7309724c77acc05b90281c03652fd27b6))
* **TYpings:** Allow override of property optionality ([ac24ef7](https://github.com/stencila/stencila/commit/ac24ef734e88a0d606a19511ca58525cd23d8b9e))


### Features

* **Documents:** Add documents modules to Rust and Node ([b5bfc93](https://github.com/stencila/stencila/commit/b5bfc93cfe8c171f88a8b52b9f190aa349439829))
* **Documents:** Add sepate subscription topics ([fe3563f](https://github.com/stencila/stencila/commit/fe3563f8192fa659995fd8f9d2eb2cdfd86e7074))
* **Identifiers:** Add uuids module ([34270cf](https://github.com/stencila/stencila/commit/34270cf51e0e8ecb713e6bbc3d26d27a2a400813))

## [0.67.1](https://github.com/stencila/stencila/compare/v0.67.0...v0.67.1) (2021-05-21)


### Bug Fixes

* **Desktop:** Improve configuration of `deb` builds ([de3f939](https://github.com/stencila/stencila/commit/de3f9392a046db9b8720d752a2feaa1bff095bac))
* **Routing:** Avoid resolving client-side routes as filepaths ([41408be](https://github.com/stencila/stencila/commit/41408beebac03e7770d36915c20f30448cc5bcd8))

# [0.67.0](https://github.com/stencila/stencila/compare/v0.66.0...v0.67.0) (2021-05-20)


### Bug Fixes

* **Desktop:** Fix client rendering issues when building on Ubuntu ([a12fa66](https://github.com/stencila/stencila/commit/a12fa669d796a6b36547b2f976b9447c77bf5d75))
* **Desktop:** Use OS specific location when adding Preferences menu item ([81724f4](https://github.com/stencila/stencila/commit/81724f4336d8c30442529ae61e7ed9d0442881de))
* **Plugins:** Fix rendering of available plugins ([fa4bc79](https://github.com/stencila/stencila/commit/fa4bc79cecb2488032c5e581f8b1227d00a712a3))


### Features

* **Desktop:** Add custom scrollbar styles ([9df42dd](https://github.com/stencila/stencila/commit/9df42dd34c91296076e8b404dc77579dc3bf8662))
* **Files:** Add more filetype icons ([3265995](https://github.com/stencila/stencila/commit/3265995f15cd17c1c1abe18ea239fd8d12d62757))
* **Files Sidebar:** Show empty state when project contains no files ([eaac750](https://github.com/stencila/stencila/commit/eaac7508afa10b325756427f9b406fcb1126e557))
* **Launcher:** Add support for "Recent Projects", add initial styles ([5933396](https://github.com/stencila/stencila/commit/59333968849428d420cdcf0924c6c171890f3eb9))

# [0.66.0](https://github.com/stencila/stencila/compare/v0.65.0...v0.66.0) (2021-05-19)


### Bug Fixes

* **Desktop:** Add a preferences menu item ([ed2ed86](https://github.com/stencila/stencila/commit/ed2ed86066f34686b434ad8c65ac6c8d7c5df61d))
* **Editor:** Fix UI jumping around when clicking into code editor ([3eec143](https://github.com/stencila/stencila/commit/3eec143c5f4740d7f2c0b8d57898d45e2ca8f3ad))
* **Files:** Call correct registry function on remove event ([8397e8f](https://github.com/stencila/stencila/commit/8397e8f67ffccfa37b53e24158ed77c880bf4d93))
* **Files:** Handle creation of empty nested dirs; improve robustness of updates ([425045b](https://github.com/stencila/stencila/commit/425045b9a48da06a286e96d6089a8d638200f4d4))


### Features

* **Desktop:** Add empty state message for new Project windows ([f9bc0ea](https://github.com/stencila/stencila/commit/f9bc0eaba2a6ec61d4c6747009330674173c8c52))
* **Files:** Add custom icons for various file formats ([ca133c7](https://github.com/stencila/stencila/commit/ca133c7fdd24cc4078cbe5535be133d4ba8df421))
* **Project:** Listen to project file change events and update sidebar ([dc067aa](https://github.com/stencila/stencila/commit/dc067aabbfecff772a4a8790479bc38f6b7c66d3))

# [0.65.0](https://github.com/stencila/stencila/compare/v0.64.0...v0.65.0) (2021-05-18)


### Bug Fixes

* **CLI:** Match requested value format ([fa43114](https://github.com/stencila/stencila/commit/fa43114ab9ef1ada3124624f8510f9a66934f0de))


### Features

* **Config:** Return display result ([b4999df](https://github.com/stencila/stencila/commit/b4999df5d0071cb4fbbbb5ffadd3faed15ca4497))
* **Plugins:** Return display results ([b40b7ed](https://github.com/stencila/stencila/commit/b40b7ed9f0c079f969520343922a0b5ddd624840))

# [0.64.0](https://github.com/stencila/stencila/compare/v0.63.0...v0.64.0) (2021-05-18)


### Bug Fixes

* **CLI:** Only print once; fix non-pretty rendering ([4e3d32d](https://github.com/stencila/stencila/commit/4e3d32dcc715ab508a9cb3c211bfc0868c5bf69f))
* **CLI:** Print alpha message to stderr, not stdout ([44d661c](https://github.com/stencila/stencila/commit/44d661c5d5dd398ae0b4bc81d6a9341676446ef0))
* **JSON Schemas:** Improves JSON Schema generation: ([81ecd0f](https://github.com/stencila/stencila/commit/81ecd0fa91cea487424432cd8a71759be12e4886))


### Features

* **Node.js:** Generate TypeScript types from JSON Schemas ([3d1358b](https://github.com/stencila/stencila/commit/3d1358b296652403f14a75f52628ac377fe3693d))

# [0.63.0](https://github.com/stencila/stencila/compare/v0.62.2...v0.63.0) (2021-05-17)


### Bug Fixes

* **CLI:** Remove flag gates; implement plain display ([37a9c66](https://github.com/stencila/stencila/commit/37a9c66c65a3872e5eb0fea3d8f1773a4324c44f))


### Features

* **CLI:** Allow alternative user specified formats for displaying results ([277bdf2](https://github.com/stencila/stencila/commit/277bdf2057d2d73c46d598f55f2088f78d19292a))


### Performance Improvements

* **CLI:** Lazily load syntaxes and themes; only highlight in interactive mode ([206da6c](https://github.com/stencila/stencila/commit/206da6cc69a3ae3429113cda724a901062f19b88))

## [0.62.2](https://github.com/stencila/stencila/compare/v0.62.1...v0.62.2) (2021-05-16)


### Bug Fixes

* **CLI:** Update the list of global args ([93f0a61](https://github.com/stencila/stencila/commit/93f0a61827ba928edf8b774d9984fcb471eeb3cd))
* **dependencies:** update rust crate futures to 0.3.15 ([1cd8a38](https://github.com/stencila/stencila/commit/1cd8a38670f572b46cf09a37c39f05ed7f8eba1a))
* **dependencies:** update rust crate notify to 4.0.17 ([0ca93a1](https://github.com/stencila/stencila/commit/0ca93a1c2a52a440eff2791b9923a7c41f2ac917))
* **dependencies:** update rust crate self_update to 0.27.0 ([75a71fc](https://github.com/stencila/stencila/commit/75a71fcebd4a1b8f6e3e508f5faf137680f391ed))
* **dependencies:** update rust crate serde to 1.0.126 ([b2ca64f](https://github.com/stencila/stencila/commit/b2ca64f5b9acb4b407a4ad96aebf5f8be877cd81))
* **dependencies:** update rust crate serde_with to 1.9.1 ([b32479b](https://github.com/stencila/stencila/commit/b32479b282ce0798e23bf0aa334bfef3ec862c74))
* **dependencies:** update rust crate tokio to 1.6.0 ([50b485c](https://github.com/stencila/stencila/commit/50b485c30b8e354e57fce97238ec78b1a911984f))

## [0.62.1](https://github.com/stencila/stencila/compare/v0.62.0...v0.62.1) (2021-05-16)


### Bug Fixes

* **File watching:** Allow glob patterns to be excluded ([37a33c3](https://github.com/stencila/stencila/commit/37a33c337cae4b76d417020c110fb849a0933cfb))
* **Files:** Publish a refresh event when file registry is refreshed ([57d9190](https://github.com/stencila/stencila/commit/57d91906008b1920eb5fb7bc0951507398a34923))


### Performance Improvements

* **Files:** Use cache of files ignored ([f4c0308](https://github.com/stencila/stencila/commit/f4c0308bfae40bd76fa57d477095bc991860ff1c))
* **Files:** Use parallel walk to do initial collection of files for a project ([c953b05](https://github.com/stencila/stencila/commit/c953b0554a65ef6eb48dd7722e1d0d71cca0f986))

# [0.62.0](https://github.com/stencila/stencila/compare/v0.61.0...v0.62.0) (2021-05-14)


### Bug Fixes

* **Files:** Use a BTreeMap and ignore project folder ([a153c9c](https://github.com/stencila/stencila/commit/a153c9c8ba1884a3629037ab98c7dfaf9d8161a7))
* **Pubsub:** Make publish "fire and forget" ([ed10073](https://github.com/stencila/stencila/commit/ed10073c276b2c5bccb7e6b243161fd480d750a7))


### Features

* **Files:** Add file watching with publishing events ([7781645](https://github.com/stencila/stencila/commit/7781645cad72d08abb46e666bb036c4966ad412c))
* **Files:** Add files to project properties ([7e52b57](https://github.com/stencila/stencila/commit/7e52b57be6b1888e3b5749024256831068fa1c91))
* **Files:** Add format property and media type fallbacks ([287a732](https://github.com/stencila/stencila/commit/287a73249598d6bac2071f8f94f7b0b0f3848afc))
* **Files:** Add modified and size properties ([5f78cb4](https://github.com/stencila/stencila/commit/5f78cb442280e83503fbe121e5198341a9473a64))
* **Files:** Mirror file system changes in memory ([6f027c4](https://github.com/stencila/stencila/commit/6f027c4c72b7cac33cafa3223ced9f10d95f6fcc))
* **Files:** Respect gitignore files including during watching ([7ca11bb](https://github.com/stencila/stencila/commit/7ca11bb8321d597237c99661adf4fc7161de94aa))
* **Projects:**  Add CLI commands for initializing and showing projects ([bf8c34c](https://github.com/stencila/stencila/commit/bf8c34c231aeffbee78115949e9766096ee44a1a))
* **Projects:** Add Node bindings for projects ([063d4ea](https://github.com/stencila/stencila/commit/063d4ea1acf3e7d77affabea6f6939d1f3d8acbf))
* **Projects:** Add Rust projects module ([253c00c](https://github.com/stencila/stencila/commit/253c00cb4f10b62149f67f91f62a194a2a45aab7))
* **Projects:** Resolve main file path; add name to file description ([dcfb3f1](https://github.com/stencila/stencila/commit/dcfb3f12b3694e8ec2f3903dd7e57d688cc38e3d))

# [0.61.0](https://github.com/stencila/stencila/compare/v0.60.0...v0.61.0) (2021-05-12)


### Bug Fixes

* **Desktop:** Fix plugins settings view title ([35835b0](https://github.com/stencila/stencila/commit/35835b04773a53137d002f4d024f80c194424679))


### Features

* **Desktop:** Set customized window title for different views ([c1dfdf1](https://github.com/stencila/stencila/commit/c1dfdf124becb507255c2055b7f5eb96faf80ceb))
* **i18n:** Add foundation for internationalization ([8b868cb](https://github.com/stencila/stencila/commit/8b868cbb09288aaa374c17bb40588aa9183f48ac))

# [0.60.0](https://github.com/stencila/stencila/compare/v0.59.0...v0.60.0) (2021-05-09)


### Bug Fixes

* **dependencies:** update dependency @mdx-js/react to v1.6.22 ([48c673f](https://github.com/stencila/stencila/commit/48c673fabb4f8a941d5e4cd4d2ea7c31b9ac24d0))
* **dependencies:** update rust crate jsonschema to 0.9.0 ([b574365](https://github.com/stencila/stencila/commit/b5743654fa18a0e048f09f9fe9cb94608a863dd8))
* **dependencies:** update rust crate neon to 0.8.1 ([664e534](https://github.com/stencila/stencila/commit/664e5345e4f965f144ad046eb8a4e6cbe20c5e68))
* **dependencies:** update rust crate regex to 1.5.4 ([bb12f1a](https://github.com/stencila/stencila/commit/bb12f1a552ea26f9928605eb1ab8b0292c3eeee3))
* **dependencies:** update rust crate url to 2.2.2 ([80e8b8e](https://github.com/stencila/stencila/commit/80e8b8ed850010c4a0dfb05a8941fe1ce8176977))


### Features

* **Desktop:** Add ability to check for plugin updates ([45fd4b0](https://github.com/stencila/stencila/commit/45fd4b00f6259d23bba6804ef548e53480ff4250))
* **Desktop:** Add ability to manage plugin installations ([1969153](https://github.com/stencila/stencila/commit/196915379a3719bfb8d46b54eb2c271cc87c287c))
* **Desktop:** Add Settings window router ([65e9ca0](https://github.com/stencila/stencila/commit/65e9ca0c69194f32d254c253b4dcbfa5f4c268d0))

# [0.59.0](https://github.com/stencila/stencila/compare/v0.58.0...v0.59.0) (2021-05-06)


### Bug Fixes

* **Plugins:** Make image optional ([182bbcd](https://github.com/stencila/stencila/commit/182bbcd00f819012fffd0ef249733bb1db72a506))


### Features

* **Desktop:** Initial foundation for adding settings views ([81d7a09](https://github.com/stencila/stencila/commit/81d7a090b2396db4f4dd3519c4a37386eb5a0e02))
* **Plugins:** Add image property to plugin manifest struct ([9d72e21](https://github.com/stencila/stencila/commit/9d72e21c2c4c4adaae5ca1b8b0521e023420d1e9))

# [0.58.0](https://github.com/stencila/stencila/compare/v0.57.1...v0.58.0) (2021-05-05)


### Bug Fixes

* **Logging:** Improve formatting of plain and filter levels properly ([63e80cb](https://github.com/stencila/stencila/commit/63e80cb10de59267cabfc4f05fa822a80c2a8313))
* **Logging & Config:** Make config properties optional ([b3fa8ae](https://github.com/stencila/stencila/commit/b3fa8aeb4929f0a607253dc2a12166e1edc44426))
* **Plugins:** Remove Docker container when collecting plugin manifest ([ee488ef](https://github.com/stencila/stencila/commit/ee488efa60480fbe85e3290f1ef38fa08a1a0e27))
* **Rust:** Update dependencies ([7e2dcf4](https://github.com/stencila/stencila/commit/7e2dcf4519f63c4bebe8b2791c5212a5dd6108af))


### Features

* **CLI:** Add display of progress events ([f925b5f](https://github.com/stencila/stencila/commit/f925b5fa694f94cd1f30dfca23a4907be6700826))
* **CLI:** Add log level and log format options ([67d87a7](https://github.com/stencila/stencila/commit/67d87a71dce95eb99460a42df02ec2db770564c4))
* **Logging:** Add --trace flag ([7122b19](https://github.com/stencila/stencila/commit/7122b1990a714c522e916da42f9aeba6dbe704a8))

## [0.57.1](https://github.com/stencila/stencila/compare/v0.57.0...v0.57.1) (2021-05-03)


### Bug Fixes

* **CLI:** Make log output more compact ([49b5589](https://github.com/stencila/stencila/commit/49b55892a76c31ba337fe2645b567a03324e7d09)), closes [#892](https://github.com/stencila/stencila/issues/892)
* **Rust:** Update dependencies ([fdb032e](https://github.com/stencila/stencila/commit/fdb032e4c476213b070feff0a5e89faa75d19237))

# [0.57.0](https://github.com/stencila/stencila/compare/v0.56.2...v0.57.0) (2021-05-01)


### Features

* **Docs:** Add Asciicasts player component ([d95db64](https://github.com/stencila/stencila/commit/d95db6434bc5014595dcafa94a3637384c39f9ee))

## [0.56.2](https://github.com/stencila/stencila/compare/v0.56.1...v0.56.2) (2021-04-30)


### Bug Fixes

* **Release:** Publish the correct file for Linux ([ec958c8](https://github.com/stencila/stencila/commit/ec958c8ed92d6bb9cb9897b96a8b0ac19c0cc099))

## [0.56.1](https://github.com/stencila/stencila/compare/v0.56.0...v0.56.1) (2021-04-30)


### Bug Fixes

* **CLI:** Do not should env var section on errors ([a3eb92d](https://github.com/stencila/stencila/commit/a3eb92d41aee10d328420edb3031cdb999cf6ccd))

# [0.56.0](https://github.com/stencila/stencila/compare/v0.55.0...v0.56.0) (2021-04-29)


### Features

* **Desktop:** Add Stencila CLI as a dependency ([ac3e30d](https://github.com/stencila/stencila/commit/ac3e30d9fe16058393d636b5dee4627e2737a81e))
* **Desktop:** Bootstrap client using electron-forge ([12c5099](https://github.com/stencila/stencila/commit/12c5099e90cc61c06dc34837f6bec67c443f94e0))

# [0.55.0](https://github.com/stencila/stencila/compare/v0.54.1...v0.55.0) (2021-04-29)


### Bug Fixes

* **dependencies:** update rust crate jsonschema to 0.8.0 ([675ae18](https://github.com/stencila/stencila/commit/675ae18be29a788c18add78ec2efd843b29e3e0d))
* **dependencies:** update rust crate regex to 1.4.6 ([83357b0](https://github.com/stencila/stencila/commit/83357b093deb2cecc2249845460c5a1832d5a04b))
* **dependencies:** update rust crate termimad to 0.10.2 ([1b9a9ca](https://github.com/stencila/stencila/commit/1b9a9ca837e96fa5400f960bbdf61b5b7ee7c819))
* **Plugins:** Do not attempt to upgrade linked plugins ([f2450e1](https://github.com/stencila/stencila/commit/f2450e1a395f4b07cb211363abb6b4a44bc792c8))
* **Upgrade:** Use config settings only for automatic upgrades ([8c2c405](https://github.com/stencila/stencila/commit/8c2c405967e3af6f188f866735801624c1f6f1bb))


### Features

* **Rust & CLI:** Migrate to eyre for errors ([c704f02](https://github.com/stencila/stencila/commit/c704f024d0d823c1e052bd7caea46c175ca8c84d))

## [0.54.1](https://github.com/stencila/stencila/compare/v0.54.0...v0.54.1) (2021-04-28)


### Bug Fixes

* **CLI:** Add banner warning about alpha state ([c66663a](https://github.com/stencila/stencila/commit/c66663ab046205b0db8b24e292dc2101729ccc62))
* **JSON-RPC:** Use correct code for invalid params error ([e4d6650](https://github.com/stencila/stencila/commit/e4d6650a7ded284dac6b3c4caf0c5e82b8fff763))

# [0.54.0](https://github.com/stencila/stencila/compare/v0.53.0...v0.54.0) (2021-04-23)


### Bug Fixes

* **Config:** Renaming of config options to correctly generate schema; add docs ([2466e20](https://github.com/stencila/stencila/commit/2466e20c5c1ee5aa832e03d41c29c4483db13829))
* **Plugins:** Get latest manifest before attempting install ([af1e624](https://github.com/stencila/stencila/commit/af1e62440e273f1ff6abe65f26860e1bd4014653))


### Features

* **Config:** Generate JSOn Schema and expose on CLI and in Node.js bindings ([7869a92](https://github.com/stencila/stencila/commit/7869a9208ea65225202d6d240b5851ad716a6028))
* **Plugins:** Add schema function for obtaining schema of plugins; fix typings ([360f551](https://github.com/stencila/stencila/commit/360f551b56f2e02dc04e0ac58f8b80f77805352d))

# [0.53.0](https://github.com/stencila/stencila/compare/v0.52.0...v0.53.0) (2021-04-22)


### Bug Fixes

* **CLI:** Improve presentation of interactive help ([e442ead](https://github.com/stencila/stencila/commit/e442ead69e3f44764921bdc0f32d6549fc81445e))
* **dependencies:** update rust crate notify to 4.0.16 ([ca05744](https://github.com/stencila/stencila/commit/ca0574419d94fdc7fcde59b0db99b64472e4a2ce))
* **Plugins:** Avoid warning about missing package.json on NPM install ([c6d4256](https://github.com/stencila/stencila/commit/c6d4256d017b5cd942ceb5f298e5cfd6a0e30e79))
* **Plugins:** Only show next if there is one ([cf41d74](https://github.com/stencila/stencila/commit/cf41d74382ed17b17b88e9eb141e399b48d0fe44))
* **Plugins:** Replace plugin folders when installing as package ([a184f00](https://github.com/stencila/stencila/commit/a184f009fa0f63002706d7d9fe9fef1a7d189ea4))
* **Plugins:** Show blank when not installed ([0c5c60e](https://github.com/stencila/stencila/commit/0c5c60e54408ab05d52f54f5ec09a1ab0dc7fa5b))
* **Plugins:** Show registered and installed in list ([db39e48](https://github.com/stencila/stencila/commit/db39e48ce35928c9b6401f6cb1724d5e77bafdf4))
* **Plugins:** Sort list by alias ([670bd9d](https://github.com/stencila/stencila/commit/670bd9df2ff65c68fa4e31c7dd4ed0e6f752d133))


### Features

* **Node bindings:** Add ability to subscribe to logging events ([5b6421e](https://github.com/stencila/stencila/commit/5b6421e6b91c0ab53935296b6e480084c44f51cc))
* **Node bindings:** Add subscriptions module ([926eab7](https://github.com/stencila/stencila/commit/926eab78fb3ec31f5bf0cec1e8f4f5f77417c689))
* **Plugins:** Install using plugin's installUrl array ([eb4899e](https://github.com/stencila/stencila/commit/eb4899e1db2de5b2794fe8726ddf3fdb9d9a421f))

# [0.52.0](https://github.com/stencila/stencila/compare/v0.51.0...v0.52.0) (2021-04-19)


### Bug Fixes

* **Plugins:** Ensure global aliases are merged with local aliases ([93112b9](https://github.com/stencila/stencila/commit/93112b9e5efe85a708adf8a32dfbf8999e9265b9))
* **Plugins:** Handle alternative plugin states when upgrading ([b109818](https://github.com/stencila/stencila/commit/b10981896f52e09dfda859e4294ae4c661607160))
* **Plugins:** Make updates when plugin is refreshed ([a429629](https://github.com/stencila/stencila/commit/a4296296eb19eb18cc08657e811c05200fac6358))
* **Plugins:** Only upgrade plugins that are currently installed ([f63af68](https://github.com/stencila/stencila/commit/f63af68bb04a413515c0531fb3551e2fdb0f96cc))


### Features

* **Node:** Update Node bindings for plugins ([a0b0c97](https://github.com/stencila/stencila/commit/a0b0c972b621ef4ce2714a16e16502ae0283905c))
* **Plugins:** Implement install from CRAN ([1d561a3](https://github.com/stencila/stencila/commit/1d561a3b79d81cbb22cdf4848983674b2cd238d7))
* **Plugins:** Implement install from NPM ([0e2c0ae](https://github.com/stencila/stencila/commit/0e2c0ae343034082b592d90e2a69a32b19f889ef))
* **Plugins:** Implement install from PyPI ([51f0478](https://github.com/stencila/stencila/commit/51f0478eb20534991bfc33ea366e2e761e79b52a))

# [0.51.0](https://github.com/stencila/stencila/compare/v0.50.0...v0.51.0) (2021-04-17)


### Bug Fixes

* **CLI:** Print errors ([0f1253c](https://github.com/stencila/stencila/commit/0f1253c0ada95d1e8530b49093c0aa8963c5f152))
* **Plugins:** Add list_plugins with aliases; allow no confirm ([af0efac](https://github.com/stencila/stencila/commit/af0efac1a31d6e4b6e50ece8230b6fa763f5ef4d))
* **Plugins:** Display using and with aliases ([1cff1fa](https://github.com/stencila/stencila/commit/1cff1fa6ff7d24e31919391a7ec3e65052cecdeb))


### Features

* **Node bindings:** Add plugins module ([71fe53d](https://github.com/stencila/stencila/commit/71fe53db7b00f2812ca3d191e85a87539cf98ed5))

# [0.50.0](https://github.com/stencila/stencila/compare/v0.49.0...v0.50.0) (2021-04-16)


### Bug Fixes

* **Config:** Store global config in Rust [skip release] ([6fe378f](https://github.com/stencila/stencila/commit/6fe378f21d16b37e9430c59fbeb2509a157f8110))


### Features

* **Plugins:** Upgrade plugins based on current installation type ([828c37a](https://github.com/stencila/stencila/commit/828c37a41646dc2937a165c37d6021c4aa4abe29))

# [0.49.0](https://github.com/stencila/stencila/compare/v0.48.1...v0.49.0) (2021-04-15)


### Features

* **Config:** Expose validate function ([be02573](https://github.com/stencila/stencila/commit/be025735785b7b943fc1d20ff44792d99fa8a6f5))
* **Node package:** Expose config functions ([c8838b9](https://github.com/stencila/stencila/commit/c8838b9dfe2b2d26665dba0a6a9e2ced8bf1f2fe))
* **Rust:** Re-export serde ([8992211](https://github.com/stencila/stencila/commit/89922112f4420e7db8765cffb2a34bafc06cf1c8))

## [0.48.1](https://github.com/stencila/stencila/compare/v0.48.0...v0.48.1) (2021-04-14)


### Bug Fixes

* **dependencies:** update rust crate futures to 0.3.14 ([30d5ac1](https://github.com/stencila/stencila/commit/30d5ac144e5b782428e77a1c41b6fc413fa5776e))
* **dependencies:** update rust crate reqwest to 0.11.3 ([8f229ad](https://github.com/stencila/stencila/commit/8f229ad823501d249a61121b820459a2cd776e43))
* **dependencies:** update rust crate tokio to 1.5.0 ([441440a](https://github.com/stencila/stencila/commit/441440a0bc26ee2eaee7743157d75a8bc3441735))

# [0.48.0](https://github.com/stencila/stencila/compare/v0.47.0...v0.48.0) (2021-04-06)


### Bug Fixes

* **Config:** Add logs directory to dirs command ([28dc7c4](https://github.com/stencila/stencila/commit/28dc7c4299e6c1eb4068b0da160e47e19804af81))
* **Interact:** Add welcome message ([aa6c7ad](https://github.com/stencila/stencila/commit/aa6c7ad6de352f82c6e9002c07d1b81ccbce8c27))
* **Plugins:** Pass store into functions to call add/remove ([684e6b0](https://github.com/stencila/stencila/commit/684e6b0f40129f7fef605390ab671c57d601a960))


### Features

* **Inspect:** Add inspect command ([c57f5ad](https://github.com/stencila/stencila/commit/c57f5addf85531f97595c24f2b70e205adcdd3ca))
* **Interact:** Add completions, hints, validation and highlighting ([8662932](https://github.com/stencila/stencila/commit/8662932d5a25231a971c17169aebf8472d656ff9))

# [0.47.0](https://github.com/stencila/stencila/compare/v0.46.0...v0.47.0) (2021-04-05)


### Bug Fixes

* **CLI:** Consistent ordering and color for help ([71f4cd3](https://github.com/stencila/stencila/commit/71f4cd3e10ea45be6366a3eab30324963e4f126e))
* **Interact:** Do not drop last line of help ([c13824b](https://github.com/stencila/stencila/commit/c13824b53524551573d83d80e71b5b05b5f05c93))
* **Plugins:** Return error rather than logging ([b5278e1](https://github.com/stencila/stencila/commit/b5278e1e3f0ae1945e271d8ce935808698f0954b))


### Features

* **CLI:** Show coloured help ([62f8eb4](https://github.com/stencila/stencila/commit/62f8eb49e2ba8e064e22215a38dd0e5e77845c02))
* **Interact:** Add interactive mode ([8122ba0](https://github.com/stencila/stencila/commit/8122ba0961bad39a9e1d2eea5bc7a29d8e77fbf5))
* **Interact:** Allow setting and resetting of prefix ([a684126](https://github.com/stencila/stencila/commit/a684126f7bff23357aafe078651a338d7abf1cb2))

# [0.46.0](https://github.com/stencila/stencila/compare/v0.45.0...v0.46.0) (2021-04-05)


### Bug Fixes

* **CLI:** Refinements to command descriptions and options ([0c2540f](https://github.com/stencila/stencila/commit/0c2540f56bbfd2a2d33ce45e6dbfa1d2ba73940c))
* **Logging:** Initialize a temporary subscriber as soon as possible ([4c1ff46](https://github.com/stencila/stencila/commit/4c1ff463707c1e971796c2087345c9c1610d180d))
* **Logging:** Remove trace level ([ca5d829](https://github.com/stencila/stencila/commit/ca5d8292f097b2a12c5c4b1b11ebbc402a886e35))
* **RPC:** Use error data arg ([66069e1](https://github.com/stencila/stencila/commit/66069e1df6cb6f12b2db451f092d274c0493ebc5))


### Features

* **Logging:** Add configurable logging ([cd4ac32](https://github.com/stencila/stencila/commit/cd4ac3243789ce702cb488806c73d9294aecedb1))

# [0.45.0](https://github.com/stencila/stencila/compare/v0.44.0...v0.45.0) (2021-03-31)


### Bug Fixes

* **CLI:** Only run upgrade thread if not explicitly upgrading ([4ba156d](https://github.com/stencila/stencila/commit/4ba156d20e49597037661862007a900a46dd5035))
* **dependencies:** update rust crate anyhow to 1.0.40 ([de7567b](https://github.com/stencila/stencila/commit/de7567bbecba42e66323800a3ad77cf0330c51a0))
* **dependencies:** update rust crate handlebars to 3.5.4 ([5b1220c](https://github.com/stencila/stencila/commit/5b1220cdf4011e6550006abc95fed55615357a86))
* **dependencies:** update rust crate jsonschema to 0.6.1 ([ca37acb](https://github.com/stencila/stencila/commit/ca37acb63d2817a9fbf3635e25ed3c77c5130be2))
* **dependencies:** update rust crate warp to 0.3.1 ([5800b97](https://github.com/stencila/stencila/commit/5800b97b1ada4827ae2882908e7abbe1706deb6c))
* **Plugins:** Print message when no plugins are installed ([b7535b2](https://github.com/stencila/stencila/commit/b7535b2675b427d491d0eff2ec86897aee41847d))


### Features

* **CLI:** Add convert command with watch option ([e67cb20](https://github.com/stencila/stencila/commit/e67cb20ea589f40fd4d320e3aee79bc524cf0560))
* **Plugins:** Add command to unlink a local plugin ([66e6475](https://github.com/stencila/stencila/commit/66e6475aac4ec15e2f095582fc35df786fcf4274))
* **Plugins:** Read plugins at startup and display methods ([0ab348e](https://github.com/stencila/stencila/commit/0ab348ebb18fd3b9d5db8f3a4478444a84d83ebe))

# [0.44.0](https://github.com/stencila/stencila/compare/v0.43.4...v0.44.0) (2021-03-27)


### Features

* **Plugins:** Display  details about a plugin ([e93a1a2](https://github.com/stencila/stencila/commit/e93a1a2b6f1835c2cde1799a8b4602c425c3a3fc))
* **Plugins:** Display plugin list as a table ([411f6c0](https://github.com/stencila/stencila/commit/411f6c0cbaaea20b9e054a6592df19ea4195e8c5))

## [0.43.4](https://github.com/stencila/stencila/compare/v0.43.3...v0.43.4) (2021-03-24)


### Bug Fixes

* **dependencies:** update rust crate anyhow to 1.0.39 ([fe38ada](https://github.com/stencila/stencila/commit/fe38ada50044149ef1b6b1869db3d7da7a4db6f2))
* **dependencies:** update rust crate neon to 0.8.0 ([44a9602](https://github.com/stencila/stencila/commit/44a9602e13c9e0fdd808c30c46f104c68978b614))
* **dependencies:** update rust crate serde to 1.0.125 ([1c17e23](https://github.com/stencila/stencila/commit/1c17e2306afde6f883f6d0b492053d43403255d2))
* **dependencies:** update rust crate tokio to 1.4.0 ([7f4c676](https://github.com/stencila/stencila/commit/7f4c676d7c18939b1576618fe23f8b934e8bd9cf))
* **dependencies:** update rust crate validator to 0.13.0 ([72606ac](https://github.com/stencila/stencila/commit/72606ac21a339be81e89a984fba2b723aafb83e7))

## [0.43.3](https://github.com/stencila/stencila/compare/v0.43.2...v0.43.3) (2021-03-18)


### Bug Fixes

* **dependencies:** update rust crate regex to 1.4.5 ([d97670e](https://github.com/stencila/stencila/commit/d97670ef75c4d0d6996ed00ad1ffeaf0b8f41c97))

## [0.43.2](https://github.com/stencila/stencila/compare/v0.43.1...v0.43.2) (2021-03-11)


### Bug Fixes

* **Releases:** Use 7z instead of archive task ([a54d005](https://github.com/stencila/stencila/commit/a54d005a19485f327094fac30a2acc70eef9dca9))

## [0.43.1](https://github.com/stencila/stencila/compare/v0.43.0...v0.43.1) (2021-03-10)


### Bug Fixes

* **Release:** Use UPLOAD_PATH; use set -e on CI ([225d525](https://github.com/stencila/stencila/commit/225d525c2309ece08fe0c0bbc2628b2ca1ba9a38))

# [0.43.0](https://github.com/stencila/stencila/compare/v0.42.1...v0.43.0) (2021-03-10)


### Bug Fixes

* **dependencies:** update rust crate bollard to 0.10.1 ([2a091c8](https://github.com/stencila/stencila/commit/2a091c857f07ffb7a83bc9443a38febe3bed6436))
* **dependencies:** update rust crate reqwest to 0.11.2 ([6d3c08d](https://github.com/stencila/stencila/commit/6d3c08d53b3e8236b5e9cd491e36cc1531a1b8fb))
* **dependencies:** update rust crate self_update to 0.26.0 ([8141bef](https://github.com/stencila/stencila/commit/8141bef700e085e7900030b5d34954464cb41c73))
* **dependencies:** update rust crate serde to 1.0.124 ([093b70f](https://github.com/stencila/stencila/commit/093b70f0c8d8faf62767aca6e6d457e6cd270eb2))
* **dependencies:** update rust crate tokio to 1.3.0 ([3964dcf](https://github.com/stencila/stencila/commit/3964dcf5980097c754c42fa5b987b14e6e1dedae))
* **Install:** Allow for latest and location to be specified; use in Docker image ([d65b52e](https://github.com/stencila/stencila/commit/d65b52e481056b1b40eaaaebe2290c0290a5bc25))


### Features

* **Install:** Add install script and instructions for CLI ([ca2c15a](https://github.com/stencila/stencila/commit/ca2c15accb60aa0c7ac742cab0d3b1ce55b7d6ee))

## [0.42.1](https://github.com/stencila/stencila/compare/v0.42.0...v0.42.1) (2021-03-10)


### Bug Fixes

* **Docker images:** Install binary for faster build ([981cb23](https://github.com/stencila/stencila/commit/981cb23328df5ca518467a91e3a202bc7cb6e168))

# [0.42.0](https://github.com/stencila/stencila/compare/v0.41.0...v0.42.0) (2021-03-10)


### Features

* **Docker images:** Add initial versions ([ff12ab9](https://github.com/stencila/stencila/commit/ff12ab97ec2df6c58ec254efcafc117966c33de7))

# [0.41.0](https://github.com/stencila/stencila/compare/v0.40.1...v0.41.0) (2021-03-09)


### Bug Fixes

* **Load plugin:** Ignore plugin method if invalid schema ([fde35e6](https://github.com/stencila/stencila/commit/fde35e6c60c7c7feebd14d3075021fd986dda8d7))


### Features

* **Plugins:** Add plugin link subcommand; compile features schema ([7bc7e16](https://github.com/stencila/stencila/commit/7bc7e1662453cd7dd9adbb3af1007493734be224))
* **Plugins:** Inital version of plugins subcommand ([6afc011](https://github.com/stencila/stencila/commit/6afc011dada5622b3c1bc127e808d889fb00eaed))
* **Plugins:** Initial implementation for adding binary plugins ([a46315b](https://github.com/stencila/stencila/commit/a46315b2db2f7322f9e84ef7b86025634913ec13))

## [0.40.1](https://github.com/stencila/stencila/compare/v0.40.0...v0.40.1) (2021-03-05)


### Bug Fixes

* **Windows release:** Archive using task because zip not available ([49dabb6](https://github.com/stencila/stencila/commit/49dabb65dba5521ba071f33611dd52c60d91480d))

# [0.40.0](https://github.com/stencila/stencila/compare/v0.39.1...v0.40.0) (2021-03-03)


### Bug Fixes

* **dependencies:** update rust crate once_cell to 1.7.2 ([a1ba977](https://github.com/stencila/stencila/commit/a1ba977f6218f2b288e48c489eb6bc96d07ddce3))
* **dependencies:** update rust crate serde_json to 1.0.64 ([2e44fee](https://github.com/stencila/stencila/commit/2e44fee35dd55e6ecffb19112942c247b8705d72))
* **dependencies:** update rust crate tokio-tungstenite to 0.14.0 ([239d113](https://github.com/stencila/stencila/commit/239d1139ef52cf76bd29e10ffa451f4bb7a3a984))
* **Deps:** Cargo audit fix ([6d8589b](https://github.com/stencila/stencila/commit/6d8589bcfa8ef9515d072e0a312b9a218084d8f8))
* **Deps:** Use dirs-next instead of dirs ([b5fe31d](https://github.com/stencila/stencila/commit/b5fe31d0b1edb2f6ffacb8a8ec052c60cf9a5a01))
* **Docs:** Fix generation of help documentation ([f10aeb4](https://github.com/stencila/stencila/commit/f10aeb46556fd89b4c4997a27c6fcbeae1a0c7ec))


### Features

* **Config:** Add validation of config ([62a5a9b](https://github.com/stencila/stencila/commit/62a5a9b904cbd919a8e226120756d2e274bccc73))
* **Config:** Get, set and reset config using TOML ([af7b626](https://github.com/stencila/stencila/commit/af7b6269f5cd39602439a970515906b463fc97f8))


### Performance Improvements

* **Upgrade:** Release and fetch compressed binaries ([e8cdf44](https://github.com/stencila/stencila/commit/e8cdf4477e7472e3c85fb27dff9c0a1b7359d606))

## [0.39.1](https://github.com/stencila/stencila/compare/v0.39.0...v0.39.1) (2021-03-01)


### Bug Fixes

* **Release:** Drop use of upload label which was causing issues for Windows ([8ac528c](https://github.com/stencila/stencila/commit/8ac528cc9b87808576a564ce100214d82a00d3f3))


### Performance Improvements

* **Directories:** Avoid unecessary create_dir_all call ([95cfd3d](https://github.com/stencila/stencila/commit/95cfd3da7918d43a81c18aec0794c9c1402a92de))

# [0.39.0](https://github.com/stencila/stencila/compare/v0.38.2...v0.39.0) (2021-02-28)


### Features

* **Auto upgrade:** Do automatic upgrades with configurable frequency ([a4ed8bc](https://github.com/stencila/stencila/commit/a4ed8bc489d7980d5fa7bd50a258b9c8f59747d2))

## [0.38.2](https://github.com/stencila/stencila/compare/v0.38.1...v0.38.2) (2021-02-25)


### Bug Fixes

* **Release:** Avoid sed which differs on MacOS ([7377b13](https://github.com/stencila/stencila/commit/7377b13ea287a9e668fdd738ab772f68c9a1657a))
* **Release:** Use asset name when calling upload script ([c813e76](https://github.com/stencila/stencila/commit/c813e768b8d89d5dae66858b92548144ac1b69cb))

## [0.38.1](https://github.com/stencila/stencila/compare/v0.38.0...v0.38.1) (2021-02-25)


### Bug Fixes

* **Release:** Update version in top level package ([4ef4ea8](https://github.com/stencila/stencila/commit/4ef4ea8b512f9beb4ac27506a5df41d60dad0953))

# [0.38.0](https://github.com/stencila/stencila/compare/v0.37.0...v0.38.0) (2021-02-25)


### Bug Fixes

* **Config:** Handle global options ([882d456](https://github.com/stencila/stencila/commit/882d456af904ba998ff72657a4d85f1ff782c39c))


### Features

* **Upgrade:** Add options for desired version and to force upgrade ([ad28f01](https://github.com/stencila/stencila/commit/ad28f019bf1dc8bd628d2ad450efdebe99771c96))

# [0.37.0](https://github.com/stencila/stencila/compare/v0.36.7...v0.37.0) (2021-02-25)


### Features

* **Config:** Add config command ([2ab9fbe](https://github.com/stencila/stencila/commit/2ab9fbe5393cafa2cfaf66d2e618fdf883e24e9d))

## [0.36.7](https://github.com/stencila/stencila/compare/v0.36.6...v0.36.7) (2021-02-24)


### Bug Fixes

* **dependencies:** update rust crate url to 2.2.1 ([cc19037](https://github.com/stencila/stencila/commit/cc1903772e83a55f6ddb54d67c2452cf1c22bf9b))

## [0.36.6](https://github.com/stencila/stencila/compare/v0.36.5...v0.36.6) (2021-02-24)


### Bug Fixes

* **dependencies:** update rust crate tracing to 0.1.25 ([a57f933](https://github.com/stencila/stencila/commit/a57f933eb8e91369763ed2681ed1ce8b7717977c))

## [0.36.5](https://github.com/stencila/stencila/compare/v0.36.4...v0.36.5) (2021-02-24)


### Bug Fixes

* **dependencies:** update rust crate thiserror to 1.0.24 ([0cf99e8](https://github.com/stencila/stencila/commit/0cf99e8447eff64d4d8687619a785187fa8ed5e6))

## [0.36.4](https://github.com/stencila/stencila/compare/v0.36.3...v0.36.4) (2021-02-24)


### Bug Fixes

* **dependencies:** update rust crate self_update to 0.25.0 ([2b21114](https://github.com/stencila/stencila/commit/2b21114c2c532715b4409450e8f26960d05f9bdd))

## [0.36.3](https://github.com/stencila/stencila/compare/v0.36.2...v0.36.3) (2021-02-24)


### Bug Fixes

* **dependencies:** update rust crate reqwest to 0.11.1 ([328d50c](https://github.com/stencila/stencila/commit/328d50c71babe07f95473e6c0f6d8848896f9aa1))

## [0.36.2](https://github.com/stencila/stencila/compare/v0.36.1...v0.36.2) (2021-02-24)


### Bug Fixes

* **dependencies:** update rust crate once_cell to 1.6.0 ([f4e5163](https://github.com/stencila/stencila/commit/f4e51637ff8775eacdc55d61884fda25886dc331))

## [0.36.1](https://github.com/stencila/stencila/compare/v0.36.0...v0.36.1) (2021-02-24)


### Bug Fixes

* **dependencies:** update rust crate futures to 0.3.13 ([1e21537](https://github.com/stencila/stencila/commit/1e2153704742aa984eb6433f5a4230f92957932f))

# [0.36.0](https://github.com/stencila/stencila/compare/v0.35.0...v0.36.0) (2021-02-21)


### Features

* **Upgrade:** Add upgrade command for updating to most recent release ([81a5775](https://github.com/stencila/stencila/commit/81a57751a88a94f6036ae3614654a7a64e293aa1))

# [0.35.0](https://github.com/stencila/stencila/compare/v0.34.3...v0.35.0) (2021-02-20)


### Bug Fixes

* **dependencies:** pin dependencies ([ed7891a](https://github.com/stencila/stencila/commit/ed7891a03d3382e893db665f81c95d9e3b5166ab))
* **dependencies:** update dependency @stencila/encoda to ^0.98.6 ([8c6709c](https://github.com/stencila/stencila/commit/8c6709c0cfd8b9e30651d83cbf0077e82e722a47))
* **dependencies:** update dependency @stencila/encoda to v0.104.5 ([24016c0](https://github.com/stencila/stencila/commit/24016c06246000c35ce86b664dda50084e60743c))
* **dependencies:** update dependency tar to ^6.0.5 ([5b7a39d](https://github.com/stencila/stencila/commit/5b7a39d6fb3160e3785adb1614ae4e281562c679))
* **dependencies:** update dependency tar to v6.1.0 ([9fd0153](https://github.com/stencila/stencila/commit/9fd01534d96ad9d47acad2783ecbda73e79f8d58))
* **dependencies:** update dependency yargs to v16 ([29c7c7e](https://github.com/stencila/stencila/commit/29c7c7e96451c6c83aa635812f1f2b0a25c9d940))
* **dependencies:** update rust crate anyhow to 1.0.38 ([2d9e5fb](https://github.com/stencila/stencila/commit/2d9e5fb44080c7e84223bb6d6f567681e31a54fe))
* **dependencies:** update rust crate env_logger to 0.8.3 ([e019917](https://github.com/stencila/stencila/commit/e019917fdfbe7807a6189f03e3ab3eb9eca0697a))
* **Dependencies:** Update deps to latest versions ([6eff527](https://github.com/stencila/stencila/commit/6eff527c9cc1ee7127eeeee8ccd579e5297504ff))
* **Deps:** Add strum_macros ([505d1e9](https://github.com/stencila/stencila/commit/505d1e9033de94ed4463e68344c54fb573aeeb11))
* **Deps:** Cargo audit fix ([1aca400](https://github.com/stencila/stencila/commit/1aca40075415e41c1a1c21ea12d2ed59de13d3d3))
* **Deps:** Update Encoda and yargs ([980c0bd](https://github.com/stencila/stencila/commit/980c0bda997dc912b4b5b222c7ca4c5c3ea29363))
* **Deps:** Update tokio, warp etc ([0bbc1e4](https://github.com/stencila/stencila/commit/0bbc1e48300d1c3ab14694005d1eee851c90e62a))
* **Docs:** Skip schema coercion as it loses necessary meta data ([67a01c7](https://github.com/stencila/stencila/commit/67a01c7879988669b41e6db1053aac7dfab51b50))


### Features

* **JWT:** Add JSON Web Token authorization ([075f407](https://github.com/stencila/stencila/commit/075f407a70fa97a0f3d68647f3c2ba685c3a9ca7))
* **Node:** Very preliminary version of Stencila for Node.js package ([595308b](https://github.com/stencila/stencila/commit/595308be17a3106543e456233e7133eda154bebf))
* **Open:** Add open command for opening  a stencil in browser ([29afbe1](https://github.com/stencila/stencila/commit/29afbe17d36649b11b09e2032db4fae1de715cb9))
* **R:** Very preliminary version of Stencila for R package ([7aed77e](https://github.com/stencila/stencila/commit/7aed77e91712843f44f232a40b51832253041cbb))
* **Rust:** Add the execute command ([23832b2](https://github.com/stencila/stencila/commit/23832b21f8e2cef57e968e4c30ae733f85663e7d))
* **Serve & request:** Add server and user-agent headers ([00f0335](https://github.com/stencila/stencila/commit/00f0335e19cbb45d74d608e09a5b9ca95647abfd))

## [0.34.3](https://github.com/stencila/stencila/compare/v0.34.2...v0.34.3) (2020-11-06)


### Bug Fixes

* **dependencies:** update dependency @stencila/logga to v3 ([8fe1f98](https://github.com/stencila/stencila/commit/8fe1f98939e01a48d0b7174438d9cd9a2f695608))

## [0.34.2](https://github.com/stencila/stencila/compare/v0.34.1...v0.34.2) (2020-08-27)


### Bug Fixes

* **dependencies:** update dependency @stencila/encoda to ^0.98.5 ([b206f67](https://github.com/stencila/stencila/commit/b206f6768e86a4b068a537cfdb7262d5f8aa756d))

## [0.34.1](https://github.com/stencila/stencila/compare/v0.34.0...v0.34.1) (2020-08-05)


### Bug Fixes

* **dependencies:** update dependency @stencila/encoda to ^0.97.3 ([285e573](https://github.com/stencila/stencila/commit/285e573da2e04a6f67b33e302429eb1fdaf4e43d))

# [0.34.0](https://github.com/stencila/stencila/compare/v0.33.5...v0.34.0) (2020-07-20)


### Bug Fixes

* **Deps:** Remove opn ([6b5bb49](https://github.com/stencila/stencila/commit/6b5bb499cb715c288335f0944a3171917268ead3))
* **Docs:** Fix Intercom doc link generation ([5f8cda6](https://github.com/stencila/stencila/commit/5f8cda61a97198ff9839770bf5c822c3b4838111))
* **Docs:** Fix related articles section generation ([6cad5c3](https://github.com/stencila/stencila/commit/6cad5c326a44daca135d0f724f3d00cf4017c0ab))
* **Docs:** Fix relative links in documentation ([72b3a66](https://github.com/stencila/stencila/commit/72b3a66a2cce9bc27d9700b18f6febe2f1071b38))


### Features

* **Docs:** Add a link to help make documentation better ([6caf76a](https://github.com/stencila/stencila/commit/6caf76a2e677a976be1f32a0cb93a807b68da8d9))
* **Docs:** Terminate documentation build in case of errors ([d09d2cb](https://github.com/stencila/stencila/commit/d09d2cbfed67bee7561a8a72a899983411b91523))
* **Process:** Remove process command ([e0f9562](https://github.com/stencila/stencila/commit/e0f95625e5298a6423e8504a19f696a1130285c1))

## [0.33.5](https://github.com/stencila/stencila/compare/v0.33.4...v0.33.5) (2019-10-11)


### Bug Fixes

* Updated to encoda 0.80.1 ([02518d1](https://github.com/stencila/stencila/commit/02518d1))

## [0.33.4](https://github.com/stencila/stencila/compare/v0.33.3...v0.33.4) (2019-09-30)


### Bug Fixes

* Update Encoda to 0.80.0 ([072f340](https://github.com/stencila/stencila/commit/072f340))
* Update packages using `npm audit fix` ([81a9dcc](https://github.com/stencila/stencila/commit/81a9dcc))

## [0.33.3](https://github.com/stencila/stencila/compare/v0.33.2...v0.33.3) (2019-09-25)


### Bug Fixes

* Update Encoda to 0.78.2 ([4a6c3fa](https://github.com/stencila/stencila/commit/4a6c3fa))

## [0.33.2](https://github.com/stencila/stencila/compare/v0.33.1...v0.33.2) (2019-09-20)


### Bug Fixes

* Updated to encoda 0.78.0 ([1a3b2bc](https://github.com/stencila/stencila/commit/1a3b2bc))

## [0.33.1](https://github.com/stencila/stencila/compare/v0.33.0...v0.33.1) (2019-09-20)


### Bug Fixes

* Updated to encoda 0.77.1 for relative zip dir fixes ([9ab97bd](https://github.com/stencila/stencila/commit/9ab97bd))

# [0.33.0](https://github.com/stencila/stencila/compare/v0.32.1...v0.33.0) (2019-09-17)


### Features

* **Zip archive:** Add option to create a zip archive ([88c9ac7](https://github.com/stencila/stencila/commit/88c9ac7))

## [0.32.1](https://github.com/stencila/stencila/compare/v0.32.0...v0.32.1) (2019-09-15)


### Bug Fixes

* **Packaging:** Fix to library inclusion in macOS build ([4a8627e](https://github.com/stencila/stencila/commit/4a8627e))

# [0.32.0](https://github.com/stencila/stencila/compare/v0.31.1...v0.32.0) (2019-09-13)


### Features

* **Deps:** Upgrade Encoda to 0.75.4 ([1528d09](https://github.com/stencila/stencila/commit/1528d09))

## [0.31.1](https://github.com/stencila/stencila/compare/v0.31.0...v0.31.1) (2019-09-10)


### Bug Fixes

* **CI:** Do no skip CI on tag to trigger new release ([530365f](https://github.com/stencila/stencila/commit/530365f))

# [0.31.0](https://github.com/stencila/stencila/compare/v0.30.5...v0.31.0) (2019-09-10)


### Features

* **Convert:** Upgrade Encoda, allow for multiple convert output files ([d299320](https://github.com/stencila/stencila/commit/d299320))

## [0.30.5](https://github.com/stencila/stencila/compare/v0.30.4...v0.30.5) (2019-09-04)


### Bug Fixes

* **CLI:** Add global error handler ([fef2000](https://github.com/stencila/stencila/commit/fef2000))
* **Encoda:** Update encoda to 0.71.2 ([658e2bc](https://github.com/stencila/stencila/commit/658e2bc))

## [0.30.3](https://github.com/stencila/stencila/compare/v0.30.2...v0.30.3) (2019-09-03)


### Bug Fixes

* **Convert:** Only default to md for stdin ([f4a0332](https://github.com/stencila/stencila/commit/f4a0332))
* **Logging:** Update and configure logga ([4c784cb](https://github.com/stencila/stencila/commit/4c784cb))
* **Package:** Update dependencies and refactor accordingly ([49fffc2](https://github.com/stencila/stencila/commit/49fffc2))
* **Web:** Remove extra argument ([c5ce354](https://github.com/stencila/stencila/commit/c5ce354))
