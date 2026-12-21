use std::path::PathBuf;

use clap::Parser;
use eyre::{OptionExt, Result, bail};
use tokio::sync::oneshot;

use stencila_cli_utils::{color_print::cstr, message};
use stencila_document::Document;
use stencila_server::{ServeOptions, ServerStarted, get_server_token};

/// Open a document in the browser
///
/// Opens a document in the browser. If the path supplied is a folder then
/// the first file with name `index.*`, `main.*`, or `readme.*` will be opened.
#[derive(Debug, Parser)]
#[command(after_long_help = CLI_AFTER_LONG_HELP)]
pub struct Cli {
    /// The path to the document or parent folder
    ///
    /// Defaults to the current folder.
    #[arg(default_value = ".")]
    path: PathBuf,

    #[arg(hide = true)]
    target: Option<String>,
}

pub static CLI_AFTER_LONG_HELP: &str = cstr!(
    "<bold><b>Examples</b></bold>
  <dim># Open a specific document locally</dim>
  <b>stencila open</b> <g>document.md</g>

  <dim># Open current directory (finds index/main/readme)</dim>
  <b>stencila open</b>
"
);

impl Cli {
    pub fn new(path: PathBuf) -> Self {
        Self { path, target: None }
    }

    pub async fn run(self) -> Result<()> {
        if self
            .target
            .as_deref()
            .is_some_and(|target| target != "local")
        {
            bail!("Only local preview is supported.");
        }

        // Resolve the path to a document file
        let Some(file) = Document::resolve_file(&self.path)? else {
            bail!(
                "Unable to resolve which document file to open from path {}",
                self.path.display()
            )
        };

        let file = file.canonicalize()?;

        // Serve the parent directory of the file
        let dir = file
            .parent()
            .ok_or_eyre("File has no parent")?
            .to_path_buf();

        // Get (or generate) a server token so it can be included in the URL
        let server_token = get_server_token();

        message("🖥️ Starting local preview server");

        let (started_tx, started_rx) = oneshot::channel::<ServerStarted>();

        // Serve the directory
        let options = ServeOptions {
            dir: dir.clone(),
            server_token: Some(server_token.clone()),
            started_sender: Some(started_tx),
            ..Default::default()
        };
        let serve = tokio::spawn(async move { stencila_server::serve(options).await });

        let started = match started_rx.await {
            Ok(started) => started,
            Err(_) => {
                serve.await??;
                bail!("Server stopped before startup completed");
            }
        };

        // Open the browser to the login page with redirect to the document path
        let path = file.strip_prefix(&dir)?.to_string_lossy();
        let url = format!(
            "http://127.0.0.1:{}/~login?sst={server_token}&next={path}",
            started.port
        );
        webbrowser::open(&url)?;

        // Await the serve task
        serve.await??;

        Ok(())
    }
}
