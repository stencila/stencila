---
title: "`stencila outputs`"
description: Manage workspace outputs
---

Manage workspace outputs

# Usage

```sh
stencila outputs [COMMAND]
```

# Examples

```bash
# List configured outputs
stencila outputs
stencila outputs list
stencila outputs list --as toml

# Add an output
stencila outputs add report.pdf report.md
stencila outputs add report.pdf report.md --command render --refs main

# Remove an output
stencila outputs remove report.pdf

# Build all outputs locally
stencila outputs build

# Build specific outputs
stencila outputs build "report.pdf" "data/*.csv"

# Dry run (process in a temporary directory)
stencila outputs build --dry-run

# Ignore the refs filter
stencila outputs build --force
```

# Subcommands

| Command               | Description                      |
| --------------------- | -------------------------------- |
| [`list`](list.md)     | List configured outputs          |
| [`add`](add.md)       | Add an output configuration      |
| [`remove`](remove.md) | Remove an output configuration   |
| [`build`](build.md)   | Build configured outputs locally |
