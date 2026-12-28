use std::{
    env::current_dir,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use chrono::TimeDelta;
use clap::Parser;
use eyre::{Result, bail};
use indexmap::IndexMap;
use url::Url;

use stencila_cli_utils::{
    AsFormat, Code, ToStdout,
    color_print::cstr,
    message,
    tabulated::{Attribute, Cell, CellAlignment, Color, Tabulated},
};
use stencila_codec_utils::modification_time;
use stencila_dirs::closest_workspace_dir;
use stencila_remotes::{RemoteService, get_all_remote_entries, get_remotes_for_path};

/// Get the tracking status of documents
#[derive(Debug, Parser)]
#[command(after_long_help = CLI_AFTER_LONG_HELP)]
pub struct Cli {
    /// The paths of the files to get status for
    files: Vec<PathBuf>,

    /// Output the status as JSON or YAML
    #[arg(long, short)]
    r#as: Option<AsFormat>,
}

pub static CLI_AFTER_LONG_HELP: &str = cstr!(
    "<bold><b>Examples</b></bold>
  <dim># Show status of all tracked documents</dim>
  <b>stencila status</>

  <dim># Show status of specific documents</dim>
  <b>stencila status</> <g>document.md</> <g>report.md</>

  <dim># Output status as JSON</dim>
  <b>stencila status</> <c>--as</> <g>json</>
"
);

impl Cli {
    #[allow(clippy::print_stderr)]
    #[tracing::instrument]
    pub async fn run(self) -> Result<()> {
        // Use workspace root (not CWD) so paths are resolved correctly regardless of where command is run
        let workspace_dir = closest_workspace_dir(&current_dir()?, false).await?;

        let file_entries = if self.files.is_empty() {
            // No paths provided, get all tracked files from config
            match get_all_remote_entries(&workspace_dir).await? {
                Some(entries) => entries,
                None => {
                    message!("✖️  No remotes found");
                    return Ok(());
                }
            }
        } else {
            // Check that each path exists
            for path in self.files.iter() {
                if !path.exists() {
                    bail!("Path does not exist: {}", path.display())
                }
            }

            // Get remotes for specified files
            let mut entries = stencila_remotes::RemoteEntries::new();
            for path in self.files.iter() {
                let remotes: IndexMap<Url, stencila_remotes::RemoteInfo> =
                    get_remotes_for_path(path, Some(&workspace_dir))
                        .await?
                        .into_iter()
                        .map(|r| (r.url.clone(), r))
                        .collect();

                if !remotes.is_empty() {
                    entries.insert(path.clone(), remotes);
                }
            }
            entries
        };

        if let Some(format) = self.r#as {
            // Return early with formatted list
            Code::new_from(format.into(), &file_entries)?.to_stdout();
            return Ok(());
        }

        let mut table = Tabulated::new();
        table.set_header(["File/Remote", "Status", "Modified", "Pulled", "Pushed"]);

        for (path, entry) in file_entries {
            // Add file/directory row first
            let path_display = if let Ok(rel_path) = path.strip_prefix(&workspace_dir) {
                rel_path.to_string_lossy().to_string()
            } else {
                path.to_string_lossy().to_string()
            };

            let modified_at = modification_time(&path).ok();
            let exists = path.exists();

            table.add_row([
                // File path
                Cell::new(path_display).add_attribute(Attribute::Bold),
                Cell::new(if exists { "" } else { "Deleted" }).fg(Color::Red),
                // File modification time
                Cell::new(humanize_timestamp(modified_at)?).set_alignment(CellAlignment::Right),
                // Pulled & push time (not applicable to files)
                Cell::new(""),
                Cell::new(""),
            ]);

            for (url, remote) in entry {
                let service = RemoteService::from_url(&url);
                let service_name = service
                    .as_ref()
                    .map(|service| service.display_name_plural())
                    .unwrap_or(url.as_str());

                // Format remote name, including spread variant arguments if present
                let mut remote_display = format!("└ {service_name}");
                if let Some(ref args) = remote.arguments {
                    let args = args
                        .iter()
                        .map(|(k, v)| format!("{k}={v}"))
                        .collect::<Vec<_>>()
                        .join(" ");
                    remote_display += &format!(" ({args})")
                };

                table.add_row([
                    // Remote name with optional spread variant
                    Cell::new(remote_display),
                    // Remote status
                    Cell::new(if service.is_some() { "Unsupported" } else { "" })
                        .fg(Color::DarkGrey),
                    // Remote modification time
                    Cell::new("-").set_alignment(CellAlignment::Right),
                    // Pulled time
                    Cell::new((humanize_timestamp(remote.pulled_at)?).to_string())
                        .add_attribute(if remote.pulled_at.is_none() {
                            Attribute::Dim
                        } else {
                            Attribute::Reset
                        })
                        .set_alignment(CellAlignment::Right),
                    // Pushed time
                    Cell::new((humanize_timestamp(remote.pushed_at)?).to_string())
                        .add_attribute(if remote.pushed_at.is_none() {
                            Attribute::Dim
                        } else {
                            Attribute::Reset
                        })
                        .set_alignment(CellAlignment::Right),
                ]);
            }
        }

        table.to_stdout();

        Ok(())
    }
}

fn humanize_timestamp(time: Option<u64>) -> Result<String> {
    use chrono_humanize::{Accuracy, HumanTime, Tense};

    let Some(time) = time else {
        return Ok(String::from("-"));
    };

    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_secs()
        .saturating_sub(time);
    let time_delta = TimeDelta::seconds(seconds as i64);

    let mut string = HumanTime::from(time_delta).to_text_en(Accuracy::Rough, Tense::Present);
    if string == "now" {
        string.insert_str(0, "just ");
    } else {
        string.push_str(" ago");
    }

    Ok(string)
}
