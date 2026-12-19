#![recursion_limit = "256"]

use std::{env::set_var, process::exit};

use clap::Parser;
use eyre::Result;

use stencila_cli::{
    Cli, Command, errors,
    logging::{self, LoggingFormat, LoggingLevel},
    upgrade,
};
use stencila_cli_utils::message;

/// Main entry function
#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // set_var is unsafe in multithreaded processes. But, given that at very start
    // of process, and appears to be no other way to apply this options in a way
    // that is observed by dependencies, is allowed here
    #[allow(unsafe_code)]
    unsafe {
        if cli.no_color {
            set_var("NO_COLOR", "1");
        } else if cli.force_color {
            set_var("FORCE_COLOR", "1");
        }
    }

    let (log_level, log_format, error_details) = if cli.debug {
        (
            LoggingLevel::Debug,
            LoggingFormat::Pretty,
            "all".to_string(),
        )
    } else if cli.trace_logging {
        (
            LoggingLevel::Trace,
            LoggingFormat::Pretty,
            "all".to_string(),
        )
    } else {
        (cli.log_level, cli.log_format, cli.error_details.clone())
    };

    errors::setup(&error_details, cli.error_link)?;

    if matches!(cli.command, Command::Lsp) {
        stencila_lsp::run(log_level.into(), &cli.log_filter).await?
    } else {
        logging::setup(log_level, &cli.log_filter, log_format)?;
        stencila_ask::setup_cli(cli.assume_answer()).await?;

        let skip_upgrade = matches!(cli.command, Command::Upgrade(..));
        if !skip_upgrade {
            upgrade::check(false);
        }

        // Commands that report an outcome, rather than merely succeeding or
        // failing, use their own error exit status so that it is distinguishable
        // from the outcome
        let error_code = if matches!(cli.command, Command::Compare(..)) {
            2
        } else {
            1
        };

        let outcome = match cli.run().await {
            Ok(outcome) => outcome,
            Err(error) => {
                if error_details == "none" || (error_details == "auto" && !cfg!(debug_assertions)) {
                    message!("💥 <red>{}</>", error);
                } else {
                    // Same report that returning the error from `main` would render
                    #[allow(clippy::print_stderr)]
                    {
                        eprintln!("Error: {error:?}");
                    }
                }
                exit(error_code);
            }
        };

        if !skip_upgrade {
            upgrade::notify();
        }

        let exit_code = outcome.exit_code();
        if exit_code != 0 {
            exit(exit_code);
        }
    }

    Ok(())
}
