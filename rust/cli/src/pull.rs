use std::{env::current_dir, path::PathBuf};

use chrono::Utc;
use clap::Parser;
use eyre::{Result, bail, eyre};
use pathdiff::diff_paths;
use url::Url;

use stencila_cli_utils::{color_print::cstr, message};
use stencila_codec_utils::closest_git_repo;
use stencila_codecs::{DecodeOptions, EncodeOptions};
use stencila_remotes::{
    RemoteService, WatchDirection, WatchPrMode, create_and_save_watch, get_remotes_for_path,
    update_remote_timestamp,
};

/// Pull a document from a remote service
#[derive(Debug, Parser)]
#[command(after_long_help = CLI_AFTER_LONG_HELP)]
pub struct Cli {
    /// The path to the local document
    ///
    /// Use `-` to pull all documents from a multi-file email remote using their embedded path metadata.
    path: PathBuf,

    /// The URL to pull from
    ///
    /// Use an email attachment URL.
    /// If omitted, pulls from the tracked remote for this file.
    url: Option<String>,

    /// Select which remote service to pull from
    ///
    /// Use "email" to select a tracked email remote.
    #[arg(long, short, conflicts_with = "url")]
    from: Option<String>,

    /// Do not merge, just replace
    ///
    /// By default, the pulled document will be merged with the local version.
    /// Use this flag to skip merging and just replace the local file.
    #[arg(long)]
    no_merge: bool,

    /// Do not save remote to stencila.toml
    ///
    /// By default, new remotes are added to stencila.toml so team members
    /// can push/pull the same remote. Use this flag to track locally only
    /// (in .stencila/remotes.json).
    #[arg(long)]
    no_config: bool,

    /// Enable watch after successful pull
    ///
    /// Creates a watch in Stencila Cloud to automatically sync changes
    /// between the remote and repository via pull requests.
    #[arg(long, short)]
    watch: bool,

    /// The sync direction (only used with --watch)
    #[arg(long, short, requires = "watch")]
    direction: Option<WatchDirection>,

    /// The GitHub PR mode (only used with --watch)
    #[arg(long, short, requires = "watch")]
    pr_mode: Option<WatchPrMode>,

    /// Debounce time in seconds (10-86400, only used with --watch)
    ///
    /// Time to wait after detecting changes before syncing to avoid
    /// too frequent updates. Minimum 10 seconds, maximum 24 hours (86400 seconds).
    #[arg(long, value_parser = clap::value_parser!(u64).range(10..=86400), requires = "watch")]
    debounce_seconds: Option<u64>,
}

pub static CLI_AFTER_LONG_HELP: &str = cstr!(
    "<bold><b>Examples</b></bold>
  <dim># Pull from the tracked email remote</dim>
  <b>stencila pull</> <g>document.smd</>

  <dim># Pull all documents from an email attachment URL</dim>
  <b>stencila pull</> <g>-</> <g>https://api.stencila.cloud/v1/watches/wa1234567890/email/attachments</>
"
);

impl Cli {
    pub async fn run(self) -> Result<()> {
        // Validate --watch is not used with batch pull mode
        if self.path == std::path::Path::new("-") && self.watch {
            bail!("Cannot use --watch with batch pull mode");
        }

        // Validate --watch is not used with --no-config (watch ID must be stored in config)
        if self.watch && self.no_config {
            bail!("Cannot use --watch with --no-config (watch ID must be stored in stencila.toml)");
        }

        // Check for batch pull mode (path is "-")
        if self.path == std::path::Path::new("-") {
            return self.run_batch_pull().await;
        }

        let path_display = self.path.display();

        // Get remotes for the path (only if file exists)
        let remote_infos = if self.path.exists() {
            get_remotes_for_path(&self.path, None).await?
        } else {
            Vec::new()
        };

        // Determine the target to pull from
        let (service, url) = if let Some(url_str) = &self.url {
            // Positional URL provided - use it directly
            let url = Url::parse(url_str).map_err(|_| eyre!("Invalid URL: {url_str}"))?;
            let service = RemoteService::from_url(&url)
                .ok_or_else(|| eyre!("URL {url} is not from a supported remote service"))?;
            (service, url)
        } else if let Some(service_str) = &self.from {
            let service = service_str.parse::<RemoteService>()?;
            service.ensure_supported()?;
            let url = if let Ok(url) = Url::parse(service_str) {
                message!("⚠️ Passing URLs via --from is deprecated. Use a positional URL.");
                url
            } else {
                remote_infos
                    .iter()
                    .find(|info| service.matches_url(&info.url))
                    .ok_or_else(|| {
                        eyre!(
                            "No {} configured for `{path_display}`",
                            service.display_name()
                        )
                    })?
                    .url
                    .clone()
            };
            (service, url)
        } else {
            // No target or service specified, find any configured remote
            if remote_infos.is_empty() {
                if !self.path.exists() {
                    bail!(
                        "File `{path_display}` does not exist.\n\
                         Provide a URL to pull from: stencila pull {path_display} <URL>"
                    );
                }
                bail!("No remotes configured for `{path_display}`");
            }

            // Error if multiple remotes are configured
            if remote_infos.len() > 1 {
                let remotes_list = remote_infos
                    .iter()
                    .map(|info| {
                        let service = RemoteService::from_url(&info.url)
                            .map(|s| s.cli_name().to_string())
                            .unwrap_or_else(|| "unknown".to_string());
                        format!("  - {}: {}", service, info.url)
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                bail!(
                    "Multiple remotes configured for `{path_display}`:\n{remotes_list}\n\nSpecify which one to pull using its full URL."
                );
            }

            // Find which service the configured remote belongs to
            let remote_info = &remote_infos[0];
            let service = RemoteService::from_url(&remote_info.url).ok_or_else(|| {
                eyre!(
                    "Configured remote {} is not from a supported service",
                    remote_info.url
                )
            })?;

            (service, remote_info.url.clone())
        };

        service.ensure_supported()?;

        // Check if this is a new remote (not already configured)
        let existing_remote = remote_infos.iter().find(|r| r.url == url);
        let is_new_remote = existing_remote.is_none();
        let has_existing_watch = existing_remote.is_some_and(|r| r.watch_id.is_some());

        message!("⬇️ Pulling from {} at {}", service.display_name(), url);

        let modified_files = stencila_codecs::pull(
            &service,
            &url,
            &self.path,
            !self.no_merge,
            DecodeOptions::default(),
            EncodeOptions::default(),
        )
        .await?;

        message("✅ Successfully pulled from remote");

        if let Some(modified_files) = modified_files {
            if self.no_merge {
                message("✅ Local file replaced successfully");
            } else {
                message!(
                    "✅ Merge completed, {}",
                    match modified_files.len() {
                        0 => "no changes detected".to_string(),
                        1 => "1 file modified".to_string(),
                        count => format!("{count} files modified"),
                    },
                );
            }
        } else {
            message("🚫 Merge cancelled");
        }

        // Track the remote pull
        update_remote_timestamp(
            &self.path,
            url.as_ref(),
            Some(Utc::now().timestamp() as u64),
            None,
        )
        .await?;

        // Handle config saving and watch creation
        self.post_pull_config_and_watch(&url, is_new_remote, has_existing_watch)
            .await?;

        Ok(())
    }

    /// Run batch pull mode, pulling all documents from a multi-file remote
    async fn run_batch_pull(&self) -> Result<()> {
        // Get URL from positional argument or --from flag
        let url_str = self.url.as_ref().or(self.from.as_ref()).ok_or_else(|| {
            eyre!(
                "A URL is required when using `-` to pull from path metadata.\n\
                   Usage: stencila pull - <URL>"
            )
        })?;

        // Parse URL and get service
        let url = Url::parse(url_str).map_err(|_| {
            // Check if it's a service shorthand - those don't work in batch mode
            if matches!(url_str.as_str(), "gdoc" | "gdocs" | "m365" | "ghi") {
                eyre!(
                    "Batch pull requires a full URL, not a service name.\n\
                     Usage: stencila pull - <URL>"
                )
            } else {
                eyre!("Invalid URL for batch pull: {url_str}")
            }
        })?;
        let service = RemoteService::from_url(&url)
            .ok_or_else(|| eyre!("URL {url} is not from a supported remote service"))?;

        message!(
            "⬇️ Pulling from {} at {}",
            service.display_name_plural(),
            url
        );

        // Pull all files in one operation (fetches attachments once)
        // Returns (target_path, temp_file) pairs for us to convert/merge
        let Some(pulled_files) = service.pull_all(&url).await? else {
            bail!(
                "{} does not support batch pull with `-`",
                service.display_name()
            );
        };

        if pulled_files.is_empty() {
            bail!("No documents with path metadata found");
        }

        // Convert/merge each file and collect the paths that were updated
        let mut pulled_paths = Vec::new();
        for (target_path, temp_file) in pulled_files {
            // Create parent directories if needed
            if let Some(parent) = target_path.parent()
                && !parent.as_os_str().is_empty()
            {
                tokio::fs::create_dir_all(parent).await?;
            }

            if !self.no_merge && target_path.exists() {
                // Merge the pulled version with the local file
                stencila_codecs::merge(
                    temp_file.path(),
                    Some(&target_path),
                    None,
                    None,
                    false,
                    DecodeOptions::default(),
                    EncodeOptions::default(),
                    None,
                )
                .await?;
            } else {
                // Convert to target format (or replace if --no-merge)
                stencila_codecs::convert(
                    Some(temp_file.path()),
                    Some(&target_path),
                    Some(DecodeOptions::default()),
                    Some(EncodeOptions::default()),
                )
                .await?;
            }

            pulled_paths.push(target_path);
        }

        // Track each pulled file
        for path in &pulled_paths {
            update_remote_timestamp(
                path,
                url.as_ref(),
                Some(Utc::now().timestamp() as u64),
                None,
            )
            .await?;
        }

        message!("✅ Successfully pulled {} document(s):", pulled_paths.len());
        for path in &pulled_paths {
            message!("  - {}", path.display());
        }

        Ok(())
    }

    /// Handle post-pull config saving and watch creation
    ///
    /// This is called after a successful pull to:
    /// 1. Save the remote to stencila.toml (if new and not --no-config)
    /// 2. Create a watch (if --watch is specified and no existing watch)
    async fn post_pull_config_and_watch(
        &self,
        url: &Url,
        is_new_remote: bool,
        has_existing_watch: bool,
    ) -> Result<()> {
        // Save to config if this is a new remote (and not --no-config)
        if is_new_remote && !self.no_config {
            match stencila_config::config_add_remote(&self.path, url.as_ref()) {
                Ok(config_path) => {
                    let config_path = current_dir()
                        .ok()
                        .and_then(|cwd| diff_paths(&config_path, cwd))
                        .unwrap_or(config_path);
                    message!("📝 Remote added to `{}`", config_path.display());
                }
                Err(error) => {
                    if self.watch {
                        // If --watch is set and config write failed, bail out to avoid orphaned watch
                        bail!(
                            "Could not add remote to config: {}\n\
                             Watch creation skipped to avoid orphaned watch in Cloud.",
                            error
                        );
                    }
                    message!("⚠️ Could not add to config: {}", error);
                }
            }
        } else if is_new_remote && self.no_config {
            // Note: --watch with --no-config is rejected at the start of run()
            message!("💾 Remote tracked locally (not saved to `stencila.toml`)");
        }

        // Enable watch if requested
        if self.watch {
            // Skip if a watch already exists (to avoid orphaning the existing watch)
            if has_existing_watch {
                message!("👁️ Remote already has a watch configured, skipping watch creation");
                return Ok(());
            }

            // For pull, just verify we're in a git repo (file may be new/uncommitted)
            closest_git_repo(&self.path)?;

            create_and_save_watch(
                &self.path,
                url,
                self.direction,
                self.pr_mode,
                self.debounce_seconds,
            )
            .await?;

            let direction_desc = match self.direction.unwrap_or_default() {
                WatchDirection::Bi => "bi-directional",
                WatchDirection::FromRemote => "from remote only",
                WatchDirection::ToRemote => "to remote only",
            };
            message!(
                "👁️ Watch created ({}). PRs will sync changes from {}",
                direction_desc,
                url
            );
        }

        Ok(())
    }
}
