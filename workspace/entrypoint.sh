#!/usr/bin/env bash

set -euo pipefail

# Function to call when the container exits
cleanup() {
    local exit_code=$?

    # Determine status based on exit code and status file
    local status="succeeded"
    if [[ $exit_code -ne 0 ]]; then
        status="failed"
    elif [[ -f /tmp/stencila-status ]]; then
        status=$(cat /tmp/stencila-status)
        rm -f /tmp/stencila-status
    fi

    local stencila_api_key="${STENCILA_API_KEY:-${STENCILA_API_TOKEN:-}}"

    # Only call the API if STENCILA_SESSION_ID and a Stencila API key are set
    if [[ -n "${STENCILA_SESSION_ID:-}" && -n "$stencila_api_key" ]]; then
        local api_url="${STENCILA_API_URL:-https://api.stencila.cloud}"
        local url="${api_url}/v1/sessions/${STENCILA_SESSION_ID}/finished?status=${status}"
        local max_attempts=3
        local attempt=1
        local success=false

        echo "📡 Notifying Stencila Cloud that session $status"

        while [[ $attempt -le $max_attempts ]]; do
            if curl -f -s -o /dev/null -X POST "$url" \
                -H "Authorization: Bearer ${stencila_api_key}" \
                --connect-timeout 10 \
                --max-time 30; then
                success=true
                break
            fi

            if [[ $attempt -lt $max_attempts ]]; then
                local delay=$((attempt * 2))
                echo "🔄 Retry $attempt/$max_attempts failed, waiting ${delay}s..."
                sleep "$delay"
            fi
            ((attempt++))
        done

        if [[ "$success" != "true" ]]; then
            echo "⚠️ Warning: Failed to notify of session completion after $max_attempts attempts"
        fi
    fi
}

# Register cleanup function to run on script exit
trap cleanup EXIT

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
