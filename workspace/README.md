# Stencila Workspace

**A Docker image for Stencila workspace sessions**

The image runs CI jobs for Stencila projects. It includes the standalone Stencila CLI, language runtimes, and tools for repository setup and script execution.

## Pre-installed Components

### Development Tools

- `build-essential` (C/C++ compilers and build tools for native extensions)
- [GitHub CLI](https://cli.github.com/)
- [`mise`](https://mise.jdx.dev/) (tool version manager)
- [Pandoc](https://pandoc.org/) (document converter)

### Python Ecosystem

- [`uv`](https://docs.astral.sh/uv/) (fast Python package manager)
- [`ruff`](https://docs.astral.sh/ruff/) (linter and formatter)
- `pyright` (type checker)
- Common packages: `pandas`, `polars`, `matplotlib`, `seaborn`, `plotly`, `altair`, `plotnine`

### R Ecosystem

- [`lintr`](https://github.com/r-lib/lintr/) (linter)
- [`styler`](https://github.com/r-lib/styler) (code formatter)
- `pak` and `renv` (package management)
- Common packages: `tidyverse`, `data.table`, `Cairo`

## How It Works

The entrypoint runs the bundled setup script, then runs the script selected by `STENCILA_SCRIPT` from the repository root. Set `GITHUB_REPO` to clone a repository and optionally set `REPO_SUBDIR` to initialize a folder inside it. When `STENCILA_SCRIPT` is omitted or set to `none`, the container exits after setup.

The image installs the latest standalone Stencila CLI release by default. Pass `--build-arg STENCILA_VERSION=vX.Y.Z` to pin a release.

### Container User

The container runs as the `stencila` user (UID 1000, GID 1000) for improved security. System packages are installed as root during the build. User-level tools and runtime processes execute as the non-root `stencila` user. This user has passwordless sudo access for administrative tasks when needed.

The workspace directory is located at `/home/workspace` with the `stencila` user as owner.

### Environment Variables

- `GITHUB_REPO`: GitHub repository to clone (format: `owner/repo`)
- `REPO_SUBDIR`: Subdirectory within the repository to work in (optional)
- `REPO_REF`: Git reference to checkout - branch, tag, or commit (optional)
- `GITHUB_TOKEN`: GitHub authentication token for private repositories (optional)

- `STENCILA_SCRIPT`: Name of the script to run from `/home/workspace/stencila/defaults/` (e.g., `sync-to-remote.sh`, `sync-from-remote.sh`, `test-runner.sh`)

**Sync Script Variables** (when using sync scripts):
- `STENCILA_SYNC_FILE_PATH`: Path to the local file to sync (relative to repository directory)
- `STENCILA_SYNC_REMOTE_URL`: URL of the remote cloud document (e.g., Google Docs URL, OneDrive URL)

Note: Authentication for cloud services is handled by the Stencila CLI using credentials configured in your Stencila account.

### Default Dependencies and Scripts

The `defaults/` directory contains fallback package specifications and sync scripts:

**Package Specifications:**
- **`pyproject.toml`**: Python dependencies (requires Python ≥3.12)
- **`DESCRIPTION`**: R package metadata

**Initialization and Sync Scripts:**
- **`setup.sh`**: Workspace initialization script (clones repo, installs dependencies)
- **`sync-to-remote.sh`**: Pushes local file to remote cloud document using `stencila push`
- **`sync-from-remote.sh`**: Pulls remote cloud document to local file using `stencila pull`, then commits and pushes to Git

The package specifications serve two purposes:

1. **Build-time caching**: Packages are pre-installed during Docker image build for faster workspace startup
2. **Runtime fallback**: If a workspace doesn't specify its own dependencies, the defaults are used

The scripts are executed in CI mode when specified via the `STENCILA_SCRIPT` environment variable.

## Development Workflow

### Building and Testing

The `Makefile` provides convenient targets:

```bash
# Lint shell scripts
make lint

# Build Docker image
make build

# Build without cache (clean build)
make build-no-cache

# Build and run repository setup
make ci

# Enter container shell for debugging
make debug

# Tag with timestamp and push to Docker Hub
make publish
```

## Usage Examples

#### Example: Sync to Remote (Push)

Push a local file to a cloud document (e.g., Google Docs, OneDrive):

```bash
docker run \
  -e STENCILA_SCRIPT="sync-to-remote.sh" \
  -e GITHUB_REPO="owner/repo" \
  -e GITHUB_TOKEN="ghp_xxxx" \
  -e STENCILA_SYNC_FILE_PATH="docs/report.md" \
  -e STENCILA_SYNC_REMOTE_URL="https://docs.google.com/document/d/abc123..." \
  stencila/workspace
```

#### Example: Sync from Remote (Pull)

Pull changes from a cloud document and push them to the Git repository:

```bash
docker run \
  -e STENCILA_SCRIPT="sync-from-remote.sh" \
  -e GITHUB_REPO="owner/repo" \
  -e GITHUB_TOKEN="ghp_xxxx" \
  -e STENCILA_SYNC_FILE_PATH="docs/report.md" \
  -e STENCILA_SYNC_REMOTE_URL="https://onedrive.live.com/edit.aspx?..." \
  stencila/workspace
```
