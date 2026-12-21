use std::{path::Path, str::FromStr};

use eyre::{Report, bail, eyre};
use url::Url;

use stencila_codec::{eyre::Result, stencila_format::Format};

/// Remote services recognized in current and legacy configurations.
///
/// A [`RemoteService`] classifies the kind of external endpoint a remote URL
/// refers to and exposes the capabilities needed to interact with it.
///
/// Most variants correspond to services that host remote document versions of a
/// local Stencila document. Some, such as GitHub pull requests, are better
/// understood as remote review or exchange endpoints that still participate in
/// the same local-path-to-remote mapping model.
#[derive(Debug, Clone, Copy)]
pub enum RemoteService {
    /// Google Docs / Drive
    GoogleDocs,

    /// Microsoft 365 / OneDrive
    Microsoft365,

    /// GitHub Issues
    GitHubIssues,

    /// GitHub Pull Requests
    GitHubPullRequests,

    /// Stencila Email
    StencilaEmail,
}

impl FromStr for RemoteService {
    type Err = Report;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "gdoc" | "gdocs" => Ok(RemoteService::GoogleDocs),
            "m365" => Ok(RemoteService::Microsoft365),
            "ghi" => Ok(RemoteService::GitHubIssues),
            "ghpr" => Ok(RemoteService::GitHubPullRequests),
            "email" => Ok(RemoteService::StencilaEmail),
            _ => {
                let url = Url::parse(s).map_err(|_| {
                        eyre!("Invalid target or service: `{s}`. Use 'gdoc', 'm365', 'ghi', 'ghpr', 'email', or a full URL.")
                    })?;
                RemoteService::from_url(&url)
                    .ok_or_else(|| eyre!("URL {url} is not from a supported remote service"))
            }
        }
    }
}

impl RemoteService {
    /// The shorthand name used in CLI arguments.
    pub fn cli_name(&self) -> &str {
        match self {
            Self::GoogleDocs => "gdoc",
            Self::Microsoft365 => "m365",
            Self::GitHubIssues => "ghi",
            Self::GitHubPullRequests => "ghpr",
            Self::StencilaEmail => "email",
        }
    }

    /// A singular display name for user-facing messages.
    pub fn display_name(&self) -> &str {
        match self {
            Self::GoogleDocs => "Google Doc",
            Self::Microsoft365 => "Microsoft 365 doc",
            Self::GitHubIssues => "GitHub Issue",
            Self::GitHubPullRequests => "GitHub pull request",
            Self::StencilaEmail => "Stencila Email attachment",
        }
    }

    /// A plural display name for user-facing messages.
    pub fn display_name_plural(&self) -> &str {
        match self {
            Self::GoogleDocs => "Google Docs",
            Self::Microsoft365 => "Microsoft 365",
            Self::GitHubIssues => "GitHub Issues",
            Self::GitHubPullRequests => "GitHub pull requests",
            Self::StencilaEmail => "Stencila Email",
        }
    }

    /// Whether a URL belongs to this remote service family.
    pub fn matches_url(&self, url: &Url) -> bool {
        match self {
            Self::GoogleDocs => url.host_str() == Some("docs.google.com"),
            Self::Microsoft365 => {
                if let Some(host) = url.host_str() {
                    // Personal OneDrive
                    host == "onedrive.live.com" || host == "1drv.ms" ||
                    // Business OneDrive / SharePoint
                    host.ends_with("-my.sharepoint.com") || host.ends_with(".sharepoint.com")
                } else {
                    false
                }
            }
            Self::GitHubIssues => {
                matches!(url.host_str(), Some("github.com" | "www.github.com"))
                    && url.path().contains("/issues/")
            }
            Self::GitHubPullRequests => {
                matches!(url.host_str(), Some("github.com" | "www.github.com"))
                    && url.path().contains("/pull/")
            }
            Self::StencilaEmail => stencila_cloud::email::matches_url(url),
        }
    }

    /// Infer the remote service from a URL.
    pub fn from_url(url: &Url) -> Option<Self> {
        [
            Self::GoogleDocs,
            Self::Microsoft365,
            Self::GitHubIssues,
            Self::GitHubPullRequests,
            Self::StencilaEmail,
        ]
        .iter()
        .find(|service| service.matches_url(url))
        .copied()
    }

    /// Whether this service can still be accessed by this CLI.
    pub fn is_supported(&self) -> bool {
        matches!(self, Self::StencilaEmail)
    }

    /// Reject retired services before any network or filesystem operations.
    pub fn ensure_supported(&self) -> Result<()> {
        if !self.is_supported() {
            bail!("Unsupported remote service: {}", self.display_name_plural());
        }
        Ok(())
    }

    /// The interchange format used to pull from the supported service.
    pub fn pull_format(&self) -> Format {
        Format::Docx
    }

    /// Pull a document from a remote service.
    pub async fn pull(&self, url: &Url, dest: &Path, target_path: Option<&Path>) -> Result<()> {
        self.ensure_supported()?;
        stencila_cloud::email::pull(url, dest, target_path, None).await
    }

    /// Get the remote modification time as a Unix timestamp.
    pub async fn modified_at(&self, url: &Url) -> Result<u64> {
        self.ensure_supported()?;
        stencila_cloud::email::modified_at(url).await
    }

    /// Pull all documents using the remote's embedded local paths.
    pub async fn pull_all(
        &self,
        url: &Url,
    ) -> Result<Option<Vec<(std::path::PathBuf, tempfile::NamedTempFile)>>> {
        self.ensure_supported()?;
        stencila_cloud::email::pull_all(url, None).await.map(Some)
    }
}
