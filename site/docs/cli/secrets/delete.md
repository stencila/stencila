---
title: "`stencila secrets delete`"
description: Delete a secret previously set using Stencila
---

Delete a secret previously set using Stencila

# Usage

```sh
stencila secrets delete <NAME>
```

# Examples

```bash
# Delete a specific secret
stencila secrets delete GITHUB_TOKEN

# Use the remove alias instead
stencila secrets remove GITHUB_TOKEN
```

# Arguments

| Name     | Description             |
| -------- | ----------------------- |
| `<NAME>` | The name of the secret. |

# Warning

This permanently removes the secret from your system's
keyring. You'll need to set it again if you want to use
it in the future.
