---
title: "`stencila open`"
description: Open a document in the browser
---

Open a document in the browser

Opens a document in the browser. If the path supplied is a folder then the first file with name `index.*`, `main.*`, or `readme.*` will be opened.

# Usage

```sh
stencila open [PATH]
```

# Examples

```bash
# Open a specific document locally
stencila open document.md

# Open current directory (finds index/main/readme)
stencila open
```

# Arguments

| Name     | Description                                                    |
| -------- | -------------------------------------------------------------- |
| `[PATH]` | The path to the document or parent folder. Default value: `.`. |
