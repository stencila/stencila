---
title: "`stencila status`"
description: Get the tracking status of documents
---

Get the tracking status of documents

# Usage

```sh
stencila status [OPTIONS] [FILES]...
```

# Examples

```bash
# Show status of all tracked documents
stencila status

# Show status of specific documents
stencila status document.md report.md

# Output status as JSON
stencila status --as json
```

# Arguments

| Name      | Description                               |
| --------- | ----------------------------------------- |
| `[FILES]` | The paths of the files to get status for. |

# Options

| Name       | Description                                                                 |
| ---------- | --------------------------------------------------------------------------- |
| `-a, --as` | Output the status as JSON or YAML. Possible values: `json`, `yaml`, `toml`. |
