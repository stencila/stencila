---
title: "`stencila site`"
description: Manage the workspace site
---

Manage the workspace site

# Usage

```sh
stencila site [COMMAND]
```

# Examples

```bash
# View details of the workspace site
stencila site
stencila site show

# List configured routes
stencila site list

# Add a route
stencila site add / index.md
stencila site add /about/ README.md
stencila site add /old/ --redirect /new/ --status 301

# Remove a route
stencila site remove /about/
```

# Subcommands

| Command                 | Description                                         |
| ----------------------- | --------------------------------------------------- |
| [`show`](show.md)       | Show details of the workspace site                  |
| [`list`](list.md)       | List all routes (configured and file-implied)       |
| [`add`](add.md)         | Add a route                                         |
| [`remove`](remove.md)   | Remove a route                                      |
| [`render`](render.md)   | Render site content to a directory                  |
| [`preview`](preview.md) | Preview the workspace site locally with live reload |
