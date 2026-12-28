---
title: "`stencila secrets set`"
description: Set a secret used by Stencila
---

Set a secret used by Stencila

You will be prompted for the secret. Alternatively, you can echo the password into this command i.e. `echo <KEY> | stencila secrets set GITHUB_TOKEN`

# Usage

```sh
stencila secrets set <NAME>
```

# Examples

```bash
# Set a secret interactively (you'll be prompted)
stencila secrets set GITHUB_TOKEN

# Set a secret from stdin
echo "ghp_abc123..." | stencila secrets set GITHUB_TOKEN

# Use the add alias instead
stencila secrets add GITHUB_TOKEN

Security
When setting secrets interactively, your input will be
hidden. When piping from stdin, ensure your shell history
doesn't record the command with the secret value.
```

# Arguments

| Name     | Description             |
| -------- | ----------------------- |
| `<NAME>` | The name of the secret. |
