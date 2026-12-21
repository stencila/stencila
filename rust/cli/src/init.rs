use clap::Parser;
use eyre::Result;

/// Initialize a workspace with stencila.toml configuration
#[derive(Debug, Parser)]
#[command(after_long_help = stencila_config::cli::INIT_AFTER_LONG_HELP)]
pub struct Cli {
    #[command(flatten)]
    inner: stencila_config::cli::Init,
}

impl Cli {
    pub async fn run(self) -> Result<()> {
        self.inner.run().await
    }
}
