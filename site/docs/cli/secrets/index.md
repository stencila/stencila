---
title: "`stencila secrets`"
description: Manage secrets
---

Manage secrets

# Usage

```sh
stencila secrets [COMMAND]
```

# Examples

```bash
# List all configured secrets
stencila secrets

# Set a secret interactively (prompts for value)
stencila secrets set GITHUB_TOKEN

# Set a secret from stdin (pipe the value)
echo "ghp_abc123..." | stencila secrets set GITHUB_TOKEN

# Delete a secret
stencila secrets delete GITHUB_TOKEN

# Use the add/remove aliases instead
stencila secrets add GITHUB_TOKEN
stencila secrets remove GITHUB_TOKEN

Security
Secrets are stored securely using your system's keyring.
They are used to authenticate with external services and
cloud platforms.
```

# Subcommands

| Command               | Description                                   |
| --------------------- | --------------------------------------------- |
| [`list`](list.md)     | List the secrets used by Stencila             |
| [`set`](set.md)       | Set a secret used by Stencila                 |
| [`delete`](delete.md) | Delete a secret previously set using Stencila |
