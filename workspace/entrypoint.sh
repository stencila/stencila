#!/usr/bin/env bash

set -euo pipefail

# Initialize the workspace before running the requested script.
SETUP_SCRIPT="/home/workspace/stencila/defaults/setup.sh"
if [[ -f "$SETUP_SCRIPT" ]]; then
    echo "🔧 Initializing workspace..."
    (
        if [[ -n "${GITHUB_REPO:-}" ]]; then
            workspace_dir="$GITHUB_REPO${REPO_SUBDIR:+/$REPO_SUBDIR}"
            mkdir -p "$workspace_dir"
            cd "$workspace_dir"
        fi
        bash "$SETUP_SCRIPT"
    )
else
    echo "⚠️ Warning: setup.sh not found at $SETUP_SCRIPT"
fi

STENCILA_SCRIPT="${STENCILA_SCRIPT:-none}"
echo "🚀 Running in CI mode with script: ${STENCILA_SCRIPT}"

# Navigate to the repository directory for the script
if [[ -n "${GITHUB_REPO:-}" ]]; then
    REPO_DIR="/home/workspace/${GITHUB_REPO}"
    if [[ ! -d "${REPO_DIR}" ]]; then
        echo "❌ Error: Repository directory not found: ${REPO_DIR}"
        exit 1
    fi
    cd "${REPO_DIR}"
    echo "📁 Working directory: $(pwd)"
fi

# Run the specified script (unless it's "none")
if [[ "${STENCILA_SCRIPT}" != "none" ]]; then
    SCRIPT_PATH="/home/workspace/stencila/defaults/${STENCILA_SCRIPT}"
    if [[ -f "${SCRIPT_PATH}" ]]; then
        echo "▶️ Executing ${STENCILA_SCRIPT}..."
        bash "${SCRIPT_PATH}"
    else
        echo "❌ Error: Script not found at ${SCRIPT_PATH}"
        exit 1
    fi
else
    echo "✅ Setup complete. No script to execute (STENCILA_SCRIPT=none)."
fi
