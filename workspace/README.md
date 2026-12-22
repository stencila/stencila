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

- `STENCILA_SCRIPT`: A script from `/home/workspace/stencila/defaults/`, such as `on-init.sh`. The container reports success or failure through its exit status.

### Default Dependencies and Scripts

- **`pyproject.toml`**: Python dependencies (requires Python ≥3.12)
- **`DESCRIPTION`**: R package metadata
- **`setup.sh`**: Initializes the workspace and clones the repository when configured
- **`on-init.sh`**: Initializes Stencila configuration and pushes any resulting changes to the Git repository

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

## Usage Example

Initialize Stencila configuration in a repository using the CI image.

```bash
docker run --rm \
  -e GITHUB_REPO=owner/repo \
  -e GITHUB_TOKEN \
  -e STENCILA_SCRIPT=on-init.sh \
  stencila/workspace
```
