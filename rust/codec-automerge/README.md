# Automerge

Stencila stores a document as a native Automerge map. Document nodes are maps, sequences are lists, and editable strings are Automerge text objects. The format preserves the layout used by earlier Stencila Automerge files.

## Convert a document

```sh
stencila convert document.smd document.automerge
stencila convert document.automerge document.json
```

Each export starts a fresh history. Exporting over an existing file replaces its history. The root must be a map, such as an Article. Primitive values and lists can appear inside a document.

## Edit an existing document

Use the same Automerge document for reading and writing to preserve change history and object identities.

```rust
use std::path::Path;
use stencila_codec_automerge::{FromAutomerge, ToAutomerge};
use stencila_schema::{Article, shortcuts::{p, t}};

async fn append(path: &Path) -> eyre::Result<()> {
    let (mut doc, mut article) = Article::read(path).await?;
    article.content.push(p([t("Another paragraph")]));
    article.write(&mut doc, path, "Append a paragraph").await?;
    Ok(())
}
```

For in-memory edits, use `Article::load(&doc)` and `article.dump(&mut doc)`. The caller can fork and merge the underlying `AutomergeDoc`.

The `stencila-codec-automerge` crate enables the `automerge` feature of `stencila-schema`. Consumers using the traits directly with the schema must enable this feature themselves.
