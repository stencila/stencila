use std::collections::HashMap;
use std::env::current_dir;
use std::path::{Path, PathBuf};

use clap::{Args, Parser, Subcommand};
use eyre::{Result, bail};
use stencila_document::{Document, ExecuteOptions};

use stencila_cli_utils::{
    ToStdout,
    color_print::cstr,
    message,
    progress::{ProgressBar, new_items_bar, new_spinner},
    tabulated::{Cell, Color, Tabulated},
};
use stencila_config::{
    RouteSpread, SpreadMode, config_add_redirect_route, config_add_route, config_remove_route,
    config_set_route_spread, get, validate_placeholders,
};
use stencila_server::{DEFAULT_PORT, ServeOptions, ServerStarted, SiteMessage, get_server_token};
use tokio::sync::{broadcast, mpsc};

/// Helper for managing render progress display with spinner and progress bar
struct RenderProgressBar {
    spinner: ProgressBar,
    progress_bar: Option<ProgressBar>,
    completed: bool,
    label: Option<String>,
}

impl RenderProgressBar {
    fn new(initial_message: &str) -> Self {
        Self {
            spinner: new_spinner(initial_message),
            progress_bar: None,
            completed: false,
            label: None,
        }
    }

    /// Set a label to print before the progress bar starts
    fn with_label(mut self, label: &str) -> Self {
        self.label = Some(label.to_string());
        self
    }

    fn on_files_found(&mut self, documents: usize) {
        self.spinner.finish_and_clear();
        if let Some(label) = &self.label {
            message(label);
        }
        self.progress_bar = Some(new_items_bar(documents as u64, "documents"));
    }

    fn on_document_encoded(&self) {
        if let Some(pb) = &self.progress_bar {
            pb.inc(1);
        }
    }

    fn on_document_failed(&self, path: &Path, error: &str) {
        if let Some(pb) = &self.progress_bar {
            pb.println(format!("❌ Failed: {}: {}", path.display(), error));
        }
    }

    /// Finish with a message, keeping the bar visible
    fn finish_with_message(&mut self, msg: &str) {
        self.completed = true;
        self.spinner.finish_and_clear();
        if let Some(pb) = self.progress_bar.take() {
            if let Some(len) = pb.length() {
                pb.set_position(len);
            }
            pb.finish_with_message(msg.to_string());
        }
    }
}

impl Drop for RenderProgressBar {
    fn drop(&mut self) {
        self.spinner.finish_and_clear();
        if !self.completed
            && let Some(pb) = self.progress_bar.take()
        {
            pb.disable_steady_tick();
            pb.abandon_with_message("cancelled");
        }
    }
}

/// Manage the workspace site
#[derive(Debug, Parser)]
#[command(alias = "sites", after_long_help = AFTER_LONG_HELP)]
pub struct Site {
    #[command(subcommand)]
    command: Option<SiteCommand>,
}

pub static AFTER_LONG_HELP: &str = cstr!(
    "<bold><b>Examples</b></bold>
  <dim># View details of the workspace site</dim>
  <b>stencila site</>
  <b>stencila site show</>

  <dim># List configured routes</dim>
  <b>stencila site list</>

  <dim># Add a route</dim>
  <b>stencila site add</> <g>/</> <g>index.md</>
  <b>stencila site add</> <g>/about/</> <g>README.md</>
  <b>stencila site add</> <g>/old/</> <c>--redirect</> <g>/new/</> <c>--status</> <g>301</>

  <dim># Remove a route</dim>
  <b>stencila site remove</> <g>/about/</>


"
);

#[derive(Debug, Subcommand)]
enum SiteCommand {
    Show(Show),
    List(List),
    Add(Add),
    Remove(Remove),
    Render(Render),
    Preview(Preview),
}

impl Site {
    pub async fn run(self) -> Result<()> {
        let command = self.command.unwrap_or(SiteCommand::List(List::default()));

        match command {
            SiteCommand::Show(show) => show.run(),
            SiteCommand::List(list) => list.run().await,
            SiteCommand::Add(add) => add.run(),
            SiteCommand::Remove(remove) => remove.run(),
            SiteCommand::Render(render) => render.run().await,
            SiteCommand::Preview(preview) => preview.run().await,
        }
    }
}

/// Show details of the workspace site
#[derive(Debug, Args)]
#[command(after_long_help = SHOW_AFTER_LONG_HELP)]
pub struct Show {
    /// Path to the workspace directory containing stencila.toml
    ///
    /// If not specified, uses the current directory
    #[arg(long, short)]
    path: Option<std::path::PathBuf>,
}

pub static SHOW_AFTER_LONG_HELP: &str = cstr!(
    "<bold><b>Examples</b></bold>
  <dim># View details of the current workspace's site</dim>
  <b>stencila site</>
  <b>stencila site show</>

  <dim># View details of another workspace's site</dim>
  <b>stencila site show</> <c>--path</> <g>/path/to/workspace</>
"
);

impl Show {
    pub fn run(self) -> Result<()> {
        let config = if let Some(path) = self.path {
            stencila_config::load_and_validate(&path.canonicalize()?)?
        } else {
            get()?
        };

        let root = config
            .site
            .as_ref()
            .and_then(|site| site.root.as_ref())
            .map_or_else(
                || config.workspace_dir.clone(),
                |root| config.workspace_dir.join(root),
            );
        message!("Site root: {}", root.display());
        if let Some(domain) = config.site.and_then(|site| site.domain) {
            message!("Canonical domain: {}", domain);
        }
        Ok(())
    }
}

/// List all routes (configured and file-implied)
#[derive(Debug, Default, Args)]
#[command(alias = "ls", after_long_help = LIST_AFTER_LONG_HELP)]
pub struct List {
    /// Show expanded spread route variants
    ///
    /// When set, spread routes are expanded into their individual variants
    /// instead of showing the template with a variant count.
    #[arg(long, alias = "expand")]
    expanded: bool,

    /// Show routes for static files (e.g. images, CSS)
    #[arg(long)]
    statics: bool,

    /// Filter by route prefix
    ///
    /// Only show routes that start with this prefix (e.g., "/docs/")
    #[arg(long = "route")]
    route_filter: Option<String>,

    /// Filter by source file path prefix
    ///
    /// Only show routes whose source file starts with this prefix (e.g., "docs/")
    #[arg(long = "path")]
    path_filter: Option<String>,
}

pub static LIST_AFTER_LONG_HELP: &str = cstr!(
    "<bold><b>Examples</b></bold>
  <dim># List all routes (configured and file-implied)</dim>
  <b>stencila site</>
  <b>stencila site list</>

  <dim># Show expanded spread route variants</dim>
  <b>stencila site list</> <c>--expanded</>

  <dim># Show routes for static files (e.g. images)</dim>
  <b>stencila site list</> <c>--statics</>

  <dim># Filter routes by route prefix</dim>
  <b>stencila site list</> <c>--route</> <g>/docs</>

  <dim># Filter routes by source file path prefix</dim>
  <b>stencila site list</> <c>--path</> <g>docs/</>
"
);

impl List {
    pub async fn run(self) -> Result<()> {
        use stencila_site::{RouteType, list};

        let routes = list(
            self.expanded,
            self.statics,
            self.route_filter.as_deref(),
            self.path_filter.as_deref(),
            None, // No source files filter for CLI
        )
        .await?;

        if routes.is_empty() {
            message(cstr!(
                "💡 No routes found. To add a route, run <b>stencila site add ROUTE FILE</>"
            ));
            return Ok(());
        }

        let mut table = Tabulated::new();
        table.set_header(["Route", "Type", "Target"]);

        for entry in routes {
            let type_str = match entry.route_type {
                RouteType::File => "file".to_string(),
                RouteType::Redirect => "redirect".to_string(),
                RouteType::Spread => {
                    if let Some(count) = entry.spread_count {
                        format!("spread x{count}")
                    } else {
                        "spread".to_string()
                    }
                }
                RouteType::Implied => "implied".to_string(),
                RouteType::Static => "static".to_string(),
                RouteType::AutoIndex => "auto-index".to_string(),
            };

            let type_cell = match entry.route_type {
                RouteType::File => Cell::new(&type_str).fg(Color::Green),
                RouteType::Redirect => Cell::new(&type_str).fg(Color::Yellow),
                RouteType::Spread => Cell::new(&type_str).fg(Color::Magenta),
                RouteType::Implied => Cell::new(&type_str).fg(Color::Grey),
                RouteType::Static => Cell::new(&type_str).fg(Color::Blue),
                RouteType::AutoIndex => Cell::new(&type_str).fg(Color::Cyan),
            };

            // Format target with spread arguments if present
            let target_str = if let Some(args) = &entry.spread_arguments {
                let args_str: Vec<String> = args.iter().map(|(k, v)| format!("{k}={v}")).collect();
                format!("{} ({})", entry.target, args_str.join(", "))
            } else {
                entry.target.clone()
            };

            table.add_row([
                Cell::new(&entry.route).fg(Color::Cyan),
                type_cell,
                Cell::new(&target_str),
            ]);
        }

        table.to_stdout();
        Ok(())
    }
}

/// Add a route
#[derive(Debug, Args)]
#[command(after_long_help = ADD_AFTER_LONG_HELP)]
pub struct Add {
    /// Route path (e.g., "/", "/about/", "/{region}/report/")
    route: String,

    /// File to serve at this route
    file: Option<String>,

    /// Redirect URL (instead of a file)
    #[arg(long, short)]
    redirect: Option<String>,

    /// HTTP status code for redirect (301, 302, 303, 307, 308)
    #[arg(long, short)]
    status: Option<u16>,

    /// Spread mode for multi-variant routes (grid or zip)
    ///
    /// Use with routes containing placeholders like "/{region}/report/".
    /// - grid: Cartesian product of all argument values (default)
    /// - zip: Positional pairing (all arguments must have same length)
    #[arg(long, value_enum)]
    spread: Option<SpreadMode>,

    /// Arguments for spread routes (comma-delimited key=val1,val2 pairs)
    ///
    /// Example: stencila site add "/{region}/" report.smd -- region=north,south
    #[arg(last = true, allow_hyphen_values = true)]
    arguments: Vec<String>,
}

pub static ADD_AFTER_LONG_HELP: &str = cstr!(
    "<bold><b>Examples</b></bold>
  <dim># Add a file route</dim>
  <b>stencila site add</> <g>/</> <g>index.md</>
  <b>stencila site add</> <g>/about/</> <g>README.md</>

  <dim># Add a redirect</dim>
  <b>stencila site add</> <g>/old/</> <c>--redirect</> <g>/new/</>
  <b>stencila site add</> <g>/old/</> <c>--redirect</> <g>/new/</> <c>--status</> <g>301</>

  <dim># Add external redirect</dim>
  <b>stencila site add</> <g>/github/</> <c>--redirect</> <g>https://github.com/stencila/stencila</>

  <dim># Add a spread route (generates multiple variants)</dim>
  <b>stencila site add</> <g>\"/{region}/\"</> <g>report.smd</> <g>-- region=north,south</>
  <b>stencila site add</> <g>\"/{region}/{year}/\"</> <g>report.smd</> <g>-- region=north,south year=2024,2025</>
  <b>stencila site add</> <g>\"/{q}-report/\"</> <g>quarterly.smd</> <c>--spread</> <g>zip</> <g>-- q=q1,q2,q3,q4</>
"
);

impl Add {
    pub fn run(self) -> Result<()> {
        // Auto-add leading / if missing
        let route = if self.route.starts_with('/') {
            self.route
        } else {
            format!("/{}", self.route)
        };

        // Must have either file or redirect
        if self.file.is_none() && self.redirect.is_none() {
            bail!("Must specify either a file or use --redirect");
        }

        if self.file.is_some() && self.redirect.is_some() {
            bail!("Cannot specify both a file and use --redirect");
        }

        if self.status.is_some() && self.redirect.is_none() {
            bail!("--status can only be used with --redirect");
        }

        // Check for spread-related options with redirect
        if self.redirect.is_some() && (self.spread.is_some() || !self.arguments.is_empty()) {
            bail!("--spread and arguments cannot be used with --redirect");
        }

        // Check if this is a spread route (has placeholders like {region})
        let has_placeholders = route.contains('{') && route.contains('}');

        if let Some(file) = &self.file {
            let file_path = std::path::Path::new(file);
            if !file_path.exists() {
                message!("⚠️  Warning: File '{}' does not exist", file);
            }

            // Check if we have spread arguments
            if !self.arguments.is_empty() {
                // Parse arguments into HashMap
                let arguments = Self::parse_arguments(&self.arguments)?;

                if arguments.is_empty() {
                    bail!("Arguments provided but no valid key=value pairs found");
                }

                if !has_placeholders {
                    bail!(
                        "Route '{}' has no placeholders but arguments were provided. \
                         Use placeholders like /{{region}}/ for spread routes.",
                        route
                    );
                }

                // Validate that each placeholder has a corresponding argument
                validate_placeholders(&route, Some(&arguments), "Route")?;

                // Create spread config (config_set_route_spread handles path resolution)
                let spread = RouteSpread {
                    file: file.clone(),
                    spread: self.spread,
                    arguments,
                };

                config_set_route_spread(&route, &spread)?;

                let mode = self.spread.unwrap_or_default();
                message!(
                    "✅ Added spread route {} → {} (mode: {:?})",
                    route,
                    file,
                    mode
                );
            } else {
                // Simple file route
                if has_placeholders {
                    bail!(
                        "Route '{}' contains placeholders but no arguments provided. \
                         Either remove placeholders or add arguments after --.",
                        route
                    );
                }

                // config_add_route handles path resolution (relative to site.root if configured)
                let file_path = file_path
                    .canonicalize()
                    .unwrap_or_else(|_| file_path.to_path_buf());
                config_add_route(&file_path, &route)?;
                message!("✅ Added route {} → {}", route, file);
            }
        } else if let Some(redirect) = &self.redirect {
            // Add redirect route
            config_add_redirect_route(&route, redirect, self.status)?;
            let status_str = self.status.map(|s| format!(" ({})", s)).unwrap_or_default();
            message!("✅ Added redirect {} → {}{}", route, redirect, status_str);
        }

        Ok(())
    }

    /// Parse arguments from CLI format "key=val1,val2" into HashMap
    fn parse_arguments(args: &[String]) -> Result<std::collections::HashMap<String, Vec<String>>> {
        let mut result = std::collections::HashMap::new();

        for arg in args {
            let parts: Vec<&str> = arg.splitn(2, '=').collect();
            if parts.len() != 2 {
                bail!(
                    "Invalid argument format '{}'. Expected 'key=val1,val2'",
                    arg
                );
            }

            let key = parts[0].trim().to_string();
            let values: Vec<String> = parts[1].split(',').map(|s| s.trim().to_string()).collect();

            if key.is_empty() {
                bail!("Argument key cannot be empty in '{}'", arg);
            }
            if values.is_empty() || values.iter().all(|v| v.is_empty()) {
                bail!("Argument '{}' must have at least one value", key);
            }

            result.insert(key, values);
        }

        Ok(result)
    }
}

/// Remove a route
#[derive(Debug, Args)]
#[command(alias = "rm", after_long_help = REMOVE_AFTER_LONG_HELP)]
pub struct Remove {
    /// Route path to remove (e.g., "/about/")
    route: String,
}

pub static REMOVE_AFTER_LONG_HELP: &str = cstr!(
    "<bold><b>Examples</b></bold>
  <dim># Remove a route</dim>
  <b>stencila site remove</> <g>/about/</>
  <b>stencila site remove</> <g>/old/</>
"
);

impl Remove {
    pub fn run(self) -> Result<()> {
        config_remove_route(&self.route)?;
        message!("✅ Removed route {}", self.route);
        Ok(())
    }
}

/// Render site content to a directory
#[derive(Debug, Args)]
#[command(after_long_help = RENDER_AFTER_LONG_HELP)]
pub struct Render {
    /// Output directory for rendered files
    #[arg()]
    pub output: PathBuf,

    /// Source directory (uses site.root if configured, otherwise current directory)
    #[arg(long, short)]
    pub source: Option<PathBuf>,

    /// Filter by route prefix (only render matching routes)
    #[arg(long = "route")]
    pub route_filter: Option<String>,

    /// Filter by source file path prefix
    #[arg(long = "path")]
    pub path_filter: Option<String>,

    /// Base URL for web assets (themes, views, JS, CSS)
    ///
    /// Defaults to production CDN. Use this option for custom deployments
    /// or to use a local development server.
    #[arg(long)]
    pub web_base: Option<String>,
}

pub static RENDER_AFTER_LONG_HELP: &str = cstr!(
    "<bold><b>Examples</b></bold>
  <dim># Render site to a directory</dim>
  <b>stencila site render</> <g>./dist</>

  <dim># Render specific routes</dim>
  <b>stencila site render</> <g>./dist</> <c>--route</> <g>/docs/</>

  <dim># Render from a specific source</dim>
  <b>stencila site render</> <g>./dist</> <c>--source</> <g>./content</>

  <dim># Render with Content Credentials enabled in stencila.toml</dim>
  <b>stencila site render</> <g>./dist</>
"
);

impl Render {
    pub async fn run(self) -> Result<()> {
        use std::pin::pin;
        use std::time::Instant;
        use stencila_site::RenderProgress;

        // Get config and resolve source path
        let cfg = stencila_config::get()?;
        let source = if let Some(site) = &cfg.site
            && let Some(root) = &site.root
        {
            cfg.workspace_dir.join(root)
        } else {
            self.source.map_or_else(current_dir, Ok)?
        };
        let base_url = cfg
            .site
            .as_ref()
            .and_then(|s| s.domain.as_ref())
            .map(|domain| format!("https://{domain}"))
            .unwrap_or_else(|| "https://localhost".to_string());

        // Set up progress channel
        let (tx, mut rx) = mpsc::channel::<RenderProgress>(100);

        message!("🔨 Rendering site to {}", self.output.display());

        // Track start time for elapsed reporting
        let start_time = Instant::now();

        // Create progress bar
        let mut progress = RenderProgressBar::new("Discovering routes...");

        // Create the render future
        let render_future = stencila_site::render(
            &source,
            &self.output,
            &base_url,
            self.web_base.as_deref(),
            self.route_filter.as_deref(),
            self.path_filter.as_deref(),
            None, // No source files filter for CLI
            Some(tx),
            |doc_path, arguments: HashMap<String, String>| async move {
                let doc = Document::open(&doc_path, None).await?;
                let arguments: Vec<(&str, &str)> = arguments
                    .iter()
                    .map(|(name, value)| (name.as_str(), value.as_str()))
                    .collect();
                doc.call(&arguments, ExecuteOptions::default()).await?;
                Ok(doc.root().await)
            },
        );

        // Pin the future so we can poll it in select!
        let mut render_future = pin!(render_future);

        // Handle progress events while render runs
        let result = loop {
            tokio::select! {
                result = &mut render_future => break result,
                Some(event) = rx.recv() => {
                    match event {
                        RenderProgress::FilesFound { documents, .. } => {
                            progress.on_files_found(documents);
                        }
                        RenderProgress::DocumentEncoded { .. } => {
                            progress.on_document_encoded();
                        }
                        RenderProgress::DocumentFailed { path, error } => {
                            progress.on_document_failed(&path, &error);
                        }
                        RenderProgress::Complete(_) => {
                            progress.finish_with_message("rendered");
                        }
                        _ => {}
                    }
                }
            }
        };

        // Ensure progress bar cleanup
        drop(progress);

        let result = result?;

        let elapsed = start_time.elapsed().as_secs();
        message!(
            "✅ Rendered {} documents, {} static files, {} media files to {} in {}s",
            result.documents_ok.len(),
            result.static_files.len(),
            result.media_files_count,
            self.output.display(),
            elapsed
        );

        if result.media_duplicates_eliminated > 0 {
            message!(
                "♻️ {} media duplicates eliminated",
                result.media_duplicates_eliminated
            );
        }

        if !result.documents_failed.is_empty() {
            message!("⚠️ {} documents failed:", result.documents_failed.len());
            for (doc_path, error) in &result.documents_failed {
                message!("     - {}: {}", doc_path.display(), error);
            }
        }

        Ok(())
    }
}

/// Preview the workspace site locally with live reload
#[derive(Debug, Args)]
#[command(after_long_help = PREVIEW_AFTER_LONG_HELP)]
pub struct Preview {
    /// Route to open in browser (default: /)
    #[arg(default_value = "/")]
    route: String,

    /// Port to serve on
    #[arg(long, short, default_value_t = DEFAULT_PORT)]
    port: u16,

    /// Do not open browser automatically
    #[arg(long)]
    no_open: bool,

    /// Do not watch for file changes
    #[arg(long)]
    no_watch: bool,
}

pub static PREVIEW_AFTER_LONG_HELP: &str = cstr!(
    "<bold><b>Examples</b></bold>
  <dim># Preview site at root</dim>
  <b>stencila site preview</>

  <dim># Preview a specific route</dim>
  <b>stencila site preview</> <g>/docs/guide/</>

  <dim># Preview without opening browser</dim>
  <b>stencila site preview</> <c>--no-open</>

  <dim># Preview on different port</dim>
  <b>stencila site preview</> <c>--port</> <g>8080</>

  <dim># Preview without file watching</dim>
  <b>stencila site preview</> <c>--no-watch</>

  <dim># Preview with Content Credentials enabled in stencila.toml</dim>
  <b>stencila site preview</>
"
);

impl Preview {
    pub async fn run(self) -> Result<()> {
        let cfg = get()?;

        // Resolve site root
        let site_root = cfg
            .site
            .as_ref()
            .and_then(|s| s.root.as_ref())
            .map(|r| cfg.workspace_dir.join(r))
            .unwrap_or_else(|| cfg.workspace_dir.clone());

        // Create temp directory (auto-cleans on drop)
        let temp_dir = tempfile::tempdir()?;
        let temp_path = temp_dir.path().to_path_buf();

        // Serve directly from temp_path (render uses flat structure, no decompression needed)
        let serve_dir = temp_path.clone();

        // Generate server token
        let server_token = get_server_token();

        // Create shutdown channel
        let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel();
        let (started_tx, started_rx) = tokio::sync::oneshot::channel::<ServerStarted>();
        let (startup_tx, startup_rx) = tokio::sync::oneshot::channel();

        // Start server
        let requested_port = self.port;
        let server_token_clone = server_token.clone();

        // Create broadcast channel for site notifications
        // The CLI sends messages after re-rendering, server broadcasts to WebSocket clients
        let (site_notify_tx, _) = broadcast::channel::<SiteMessage>(16);
        let site_notify_tx_clone = site_notify_tx.clone();

        let server_handle = tokio::spawn(async move {
            let options = ServeOptions {
                dir: serve_dir.clone(),
                port: requested_port,
                server_token: Some(server_token_clone),
                no_startup_message: true,
                started_sender: Some(started_tx),
                startup_gate: Some(startup_rx),
                shutdown_receiver: Some(shutdown_rx),
                // Serve pre-rendered HTML files directly without document processing
                static_dir: Some(serve_dir),
                // Use broadcast channel for notifications (not file watching)
                site_notify: Some(site_notify_tx_clone),
                ..Default::default()
            };
            stencila_server::serve(options).await
        });

        let started = match started_rx.await {
            Ok(started) => started,
            Err(_) => {
                server_handle.await??;
                bail!("Server stopped before startup completed");
            }
        };
        let server_port = started.port;
        // Initial render (render() outputs uncompressed HTML with flat structure)
        message!("📁 Rendering site to temporary directory...");
        if let Err(error) =
            Self::render_site_with_progress(&site_root, &temp_path, server_port, None).await
        {
            drop(startup_tx);
            let _ = server_handle.await;
            return Err(error);
        }

        if startup_tx.send(()).is_err() {
            server_handle.await??;
            bail!("Server stopped before startup completed");
        }

        message!("🌐 Preview at http://localhost:{}", server_port);

        // Open browser
        if !self.no_open {
            let url = format!(
                "http://localhost:{}/~login?sst={}&next={}",
                server_port, server_token, self.route
            );
            if let Err(error) = webbrowser::open(&url) {
                tracing::warn!("Failed to open browser: {error}");
            }
        }

        // Watch loop or wait for Ctrl+C
        if self.no_watch {
            message!("Press Ctrl+C to stop");
            tokio::signal::ctrl_c().await?;
        } else {
            message!("👁️ Watching for changes (Ctrl+C to stop)");
            Self::watch_and_rerender_with_progress(
                &cfg.workspace_dir,
                &site_root,
                &temp_path,
                server_port,
                site_notify_tx,
            )
            .await?;
        }

        // Graceful shutdown
        message!("Shutting down...");
        let _ = shutdown_tx.send(());
        let _ = server_handle.await;

        // temp_dir drops here, cleaning up rendered files
        Ok(())
    }

    /// Render the site with CLI progress bars.
    ///
    /// Wraps the shared [`stencila_server::preview::render_site`] with
    /// a progress channel that drives [`RenderProgressBar`].
    async fn render_site_with_progress(
        source: &Path,
        output: &Path,
        port: u16,
        changed_paths: Option<&[PathBuf]>,
    ) -> Result<()> {
        use std::pin::pin;
        use stencila_site::RenderProgress;

        let (tx, mut rx) = tokio::sync::mpsc::channel::<RenderProgress>(100);

        let mut progress = RenderProgressBar::new("Discovering routes...");

        let render_future =
            stencila_server::preview::render_site(source, output, port, changed_paths, Some(tx));

        let mut render_future = pin!(render_future);

        let result = loop {
            tokio::select! {
                result = &mut render_future => break result,
                Some(event) = rx.recv() => {
                    match event {
                        RenderProgress::FilesFound { documents, .. } => {
                            progress.on_files_found(documents);
                        }
                        RenderProgress::DocumentEncoded { .. } => {
                            progress.on_document_encoded();
                        }
                        RenderProgress::DocumentFailed { path, error } => {
                            progress.on_document_failed(&path, &error);
                        }
                        RenderProgress::Complete(_) => {
                            progress.finish_with_message("rendered");
                        }
                        _ => {}
                    }
                }
            }
        };

        if result.is_ok() {
            progress.finish_with_message("rendered");
        }

        drop(progress);

        result?;
        Ok(())
    }

    /// Watch for changes and re-render with CLI progress bars and messages.
    ///
    /// Wraps the shared [`stencila_server::preview::watch_and_rerender`],
    /// consuming its [`PreviewEvent`]s and printing CLI messages.
    async fn watch_and_rerender_with_progress(
        workspace_root: &Path,
        site_root: &Path,
        output: &Path,
        port: u16,
        site_notify: broadcast::Sender<SiteMessage>,
    ) -> Result<()> {
        use stencila_server::preview::PreviewEvent;

        let (event_tx, mut event_rx) = tokio::sync::mpsc::unbounded_channel();
        let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();

        let ws_root = workspace_root.to_path_buf();
        let sr = site_root.to_path_buf();
        let out = output.to_path_buf();
        let watch_handle = tokio::spawn(async move {
            stencila_server::preview::watch_and_rerender(
                &ws_root,
                &sr,
                &out,
                port,
                site_notify,
                event_tx,
                shutdown_rx,
            )
            .await
        });

        loop {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {
                    break;
                }
                Some(event) = event_rx.recv() => {
                    match event {
                        PreviewEvent::Rerendering { files } => {
                            let display: Vec<_> = files.iter().take(3).map(String::as_str).collect();
                            let suffix = if files.len() > 3 {
                                format!(" (+{} more)", files.len() - 3)
                            } else {
                                String::new()
                            };
                            message!(
                                "🔄 Files changed: {}{}, re-rendering...",
                                display.join(", "),
                                suffix,
                            );
                        }
                        PreviewEvent::RerenderComplete => {}
                        PreviewEvent::Error(err) => {
                            message!("❌ {}", err);
                        }
                        PreviewEvent::ServerReady { .. } => {}
                    }
                }
                else => break,
            }
        }

        // Signal cooperative shutdown, then abort as fallback
        let _ = shutdown_tx.send(());
        watch_handle.abort();
        Ok(())
    }
}
