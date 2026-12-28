---
title: "`stencila outputs build`"
description: Build configured outputs locally
---

Build configured outputs locally

# Usage

```sh
stencila outputs build [OPTIONS] [OUTPUTS]...
```

# Examples

```bash
# Build all outputs
stencila outputs build

# Build specific outputs
stencila outputs build "report.pdf"

# Build outputs matching a pattern
stencila outputs build "*.pdf"

# Dry run to verify that outputs build
stencila outputs build --dry-run

# Ignore the refs filter
stencila outputs build --force
```

# Arguments

| Name        | Description                               |
| ----------- | ----------------------------------------- |
| `[OUTPUTS]` | Specific outputs to build (all if empty). |

# Options

| Name          | Description                                                                                               |
| ------------- | --------------------------------------------------------------------------------------------------------- |
| `-f, --force` | Ignore the refs filter. Possible values: `true`, `false`.                                                 |
| `--dry-run`   | Process in a temporary directory instead of writing to the destination. Possible values: `true`, `false`. |
| `--dir`       | Directory in which to write the built outputs. Default value: `dist`.                                     |
