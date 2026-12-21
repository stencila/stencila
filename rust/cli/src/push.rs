use std::path::PathBuf;

use clap::Parser;
use eyre::{Result, bail};

use stencila_cli_utils::{color_print::cstr, message};
use stencila_remotes::RemoteService;

use crate::{outputs, site};

/// Push site content and outputs to Stencila Cloud
#[derive(Debug, Parser)]
#[command(after_long_help = CLI_AFTER_LONG_HELP)]
pub struct Cli {
    /// Push site content to Stencila Cloud
    #[arg(long, conflicts_with_all = ["path", "url", "to", "remotes"])]
    site: bool,

    /// Push outputs to Stencila Cloud
    #[arg(long, conflicts_with_all = ["path", "url", "to", "remotes"])]
    outputs: bool,

    /// Push both site content and outputs
    #[arg(long, conflicts_with_all = ["site", "outputs", "path", "url", "to", "remotes"])]
    all: bool,

    #[arg(long, hide = true)]
    remotes: bool,

    #[arg(hide = true)]
    path: Option<PathBuf>,

    #[arg(hide = true)]
    url: Option<String>,

    #[arg(long, short, hide = true, conflicts_with = "url")]
    to: Option<String>,
}

pub static CLI_AFTER_LONG_HELP: &str = cstr!(
    "<bold><b>Examples</b></bold>
  <dim># Push site content and outputs</dim>
  <b>stencila push</> <c>--all</>

  <dim># Push only site content</dim>
  <b>stencila push</> <c>--site</>

  <dim># Push only outputs</dim>
  <b>stencila push</> <c>--outputs</>
"
);

impl Cli {
    pub async fn run(self) -> Result<()> {
        if let Some(target) = self.to.as_deref().or(self.url.as_deref()) {
            target.parse::<RemoteService>()?.ensure_supported()?;
            bail!("This remote service does not support push.");
        }

        if self.remotes || self.path.is_some() {
            bail!("Pushing documents to remote services is no longer supported.");
        }

        if self.all {
            if let Err(error) = self.push_site().await {
                message!("⚠️ Site push: {}", error);
            }
            if let Err(error) = self.push_outputs().await {
                message!("⚠️ Outputs push: {}", error);
            }
            return Ok(());
        }

        if self.site {
            return self.push_site().await;
        }

        if self.outputs {
            return self.push_outputs().await;
        }

        bail!("No push target specified. Use --site, --outputs, or --all.");
    }

    /// Push site content using site::Push
    async fn push_site(&self) -> Result<()> {
        message!("🌐 Pushing site...");
        let push = site::Push {
            path: PathBuf::from("."),
            force: false,
            dev: false,
        };
        push.run().await
    }

    /// Push outputs using outputs::Push
    async fn push_outputs(&self) -> Result<()> {
        message!("📦 Pushing outputs...");
        let push = outputs::Push {
            outputs: vec![],
            force: false,
            dry_run: false,
        };
        push.run().await
    }
}
