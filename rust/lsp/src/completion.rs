//! Handling of completion related messages
//!
//! https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/#textDocument_completion

use std::{path::PathBuf, sync::Arc};

use async_lsp::{
    ResponseError,
    lsp_types::{
        Command, CompletionItem, CompletionItemKind, CompletionItemLabelDetails, CompletionParams,
        CompletionResponse, CompletionTextEdit, Documentation, InsertTextFormat, MarkupContent,
        MarkupKind, Position, Range, TextEdit,
    },
};
use tokio::{fs::read_dir, sync::RwLock};

use stencila_codecs::{Format, Positions};
use stencila_kernels::KernelType;

use crate::utils::position_to_position16;

pub(super) async fn request(
    params: CompletionParams,
    _format: Format,
    source: Arc<RwLock<String>>,
) -> Result<Option<CompletionResponse>, ResponseError> {
    // Get the source before the cursor (up to start of line)
    let source = source.read().await;
    let position = params.text_document_position.position;
    let positions = Positions::new(&source);
    let end = positions
        .index_at_position16(position_to_position16(position))
        .unwrap_or(source.len());
    let start = source[..end].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let take = end - start;
    let line: String = source.chars().skip(start).take(take).collect();

    // Note two backticks here, so that autocomplete triggers on third
    if line.starts_with("``") {
        if line.contains("exec") {
            return execution_keywords(&line);
        } else {
            return kernel_snippets(position.line).await;
        }
    }

    let uri = params.text_document_position.text_document.uri;
    if uri.scheme() == "file" {
        let path = uri.path();

        if line.starts_with(":::") {
            if let Some(pos) = line.rfind("include ") {
                return file_completions(path, &line[(pos + 8)..]).await;
            }
            if let Some(pos) = line.rfind("call ") {
                return file_completions(path, &line[(pos + 5)..]).await;
            }
        }

        if let Some(pos) = line.rfind("](") {
            // Only provide completion if no closing parenthesis on line or within 24 chars of
            // opening parenthesis
            if line[pos..].find(')').is_none() || line.len().saturating_sub(pos) < 24 {
                return file_completions(path, &line[(pos + 2)..]).await;
            }
        }
    }

    if line.starts_with(":::") {
        return smd_snippets(&line, position.line);
    }

    Ok(None)
}

pub(super) async fn resolve_item(item: CompletionItem) -> Result<CompletionItem, ResponseError> {
    let item = if matches!(item.kind, Some(CompletionItemKind::FOLDER)) {
        // Trigger another completion request if the item is a folder
        CompletionItem {
            command: Some(Command {
                title: "Re-trigger completion".into(),
                command: "editor.action.triggerSuggest".into(),
                ..Default::default()
            }),
            ..item
        }
    } else {
        item
    };

    Ok(item)
}

/// Provide completion list of kernels
async fn kernel_snippets(line_num: u32) -> Result<Option<CompletionResponse>, ResponseError> {
    let items = stencila_kernels::list()
        .await
        .iter()
        .filter(|kernel| kernel.is_available() && !matches!(kernel.r#type(), KernelType::Styling))
        .enumerate()
        .filter_map(|(index, kernel)| {
            let kind = match kernel.r#type() {
                KernelType::Programming => CompletionItemKind::EVENT,
                KernelType::Database => CompletionItemKind::VARIABLE,
                KernelType::Math => CompletionItemKind::OPERATOR,
                KernelType::Diagrams => CompletionItemKind::INTERFACE,
                KernelType::Visualization => CompletionItemKind::COLOR,
                KernelType::Templating => CompletionItemKind::KEYWORD,
                KernelType::Styling => {
                    return None;
                }
            };

            let mut label = kernel.name();
            if label == "quickjs" {
                label = "js".into();
            }

            if matches!(
                kernel.r#type(),
                KernelType::Programming
                    | KernelType::Database
                    | KernelType::Diagrams
                    | KernelType::Visualization
                    | KernelType::Templating
            ) {
                label.push_str(" exec");
            }

            let lang = kernel
                .supports_languages()
                .first()
                .map(|format| format.name().to_string());
            let details = match kernel.r#type() {
                KernelType::Programming => [
                    "Run ",
                    lang.as_deref().unwrap_or("programming language"),
                    " code",
                    match kernel.name().as_str() {
                        "quickjs" => " with QuickJS",
                        "nodejs" => " with NodeJS",
                        _ => "",
                    },
                ]
                .concat(),
                KernelType::Database => "Query a database".to_string(),
                KernelType::Math => [
                    "Write math using ",
                    lang.as_deref().unwrap_or("math markup"),
                ]
                .concat(),
                KernelType::Diagrams => {
                    ["Create a diagram with ", lang.as_deref().unwrap_or("code")].concat()
                }
                KernelType::Visualization => {
                    ["Create a plot with ", lang.as_deref().unwrap_or("JSON")].concat()
                }
                KernelType::Templating => [
                    "Generate text using ",
                    lang.as_deref().unwrap_or("templates"),
                ]
                .concat(),
                KernelType::Styling => {
                    return None;
                }
            };

            let filter_text = Some(["```", &label].concat());
            let body = ["```", &label, "\n${0}\n```\n"].concat();

            Some(CompletionItem {
                kind: Some(kind),
                label,
                label_details: Some(CompletionItemLabelDetails {
                    description: Some(details),
                    ..Default::default()
                }),
                filter_text,
                insert_text_format: Some(InsertTextFormat::SNIPPET),
                text_edit: Some(CompletionTextEdit::Edit(TextEdit {
                    // Replace the whole line with the snippet
                    range: Range {
                        start: Position {
                            line: line_num,
                            character: 0,
                        },
                        end: Position {
                            line: line_num,
                            character: u32::MAX,
                        },
                    },
                    new_text: body,
                })),
                sort_text: Some(format!("{index:03}")),
                ..Default::default()
            })
        })
        .collect();

    Ok(Some(CompletionResponse::Array(items)))
}

/// Provide list of keyword for execution mode and bounds
fn execution_keywords(line: &str) -> Result<Option<CompletionResponse>, ResponseError> {
    const MODE: [&str; 5] = ["auto", "always", "lock", "need", "demand"];
    const BOUNDS: [&str; 2] = ["fork", "box"]; // Although `main` is valid keyword, it is default, so not offered in completions
    const ECHO: &str = "echo";
    const HIDE: &str = "hide";

    let mut items = Vec::new();

    // Order as defined above
    let mut order = "abcdefghijklmnopqrstuvwxyz".chars();

    let has_mode = MODE.iter().any(|word| line.contains(word));
    if !has_mode {
        items.append(
            &mut MODE
                .into_iter()
                .map(|mode| CompletionItem {
                    kind: Some(CompletionItemKind::EVENT),
                    label: mode.into(),
                    label_details: Some(CompletionItemLabelDetails {
                        description: Some(
                            match mode {
                                "demand" => "Run on demand only",
                                "need" => "Run when stale, and on demand",
                                "always" => "Always run, including on demand",
                                "auto" => "Run automatically when stale, and on demand",
                                "lock" => "Do not run, even on demand",
                                _ => "",
                            }
                            .into(),
                        ),
                        ..Default::default()
                    }),
                    sort_text: order.next().map(String::from),
                    ..Default::default()
                })
                .collect(),
        );
    }

    let has_bounds = BOUNDS.iter().any(|word| line.contains(word));
    if !has_bounds {
        items.append(
            &mut BOUNDS
                .into_iter()
                .map(|bounds| CompletionItem {
                    kind: Some(CompletionItemKind::FIELD),
                    label: bounds.into(),
                    label_details: Some(CompletionItemLabelDetails {
                        description: Some(
                            match bounds {
                                "fork" => "Run in forked kernel",
                                "box" => "Run in forked and restricted kernel",
                                _ => "",
                            }
                            .into(),
                        ),
                        ..Default::default()
                    }),
                    sort_text: order.next().map(String::from),
                    ..Default::default()
                })
                .collect(),
        );
    }

    let has_echo = line.contains(ECHO);
    if !has_echo {
        items.push(CompletionItem {
            kind: Some(CompletionItemKind::CONSTANT),
            label: ECHO.into(),
            label_details: Some(CompletionItemLabelDetails {
                description: Some("Display code".into()),
                ..Default::default()
            }),
            sort_text: order.next().map(String::from),
            ..Default::default()
        });
    }

    let has_hide = line.contains(HIDE);
    if !has_hide {
        items.push(CompletionItem {
            kind: Some(CompletionItemKind::SNIPPET),
            label: HIDE.into(),
            label_details: Some(CompletionItemLabelDetails {
                description: Some("Hide any outputs".into()),
                ..Default::default()
            }),
            sort_text: order.next().map(String::from),
            ..Default::default()
        });
    }

    Ok(Some(CompletionResponse::Array(items)))
}

/// Complete a file path relative to a document
async fn file_completions(
    doc_path: &str,
    existing_path: &str,
) -> Result<Option<CompletionResponse>, ResponseError> {
    // Return early if the doc (weirdly) has not parent dir
    let doc_path = PathBuf::from(doc_path);
    let Some(doc_dir) = doc_path.parent() else {
        return Ok(None);
    };

    // Determine the dir that items should be listed for
    let target_path = doc_dir.join(existing_path);
    let target_dir = if target_path.is_dir() {
        &target_path
    } else if target_path.is_file() || !target_path.exists() {
        match target_path.parent() {
            Some(path) => path,
            None => return Ok(None),
        }
    } else {
        return Ok(None);
    };

    let mut items = Vec::new();

    // If the existing path is empty, is "." or "..", or only contains "../"
    // and the directory has a parent then add an item for that
    if (existing_path.is_empty()
        || existing_path == "."
        || existing_path == ".."
        || existing_path.replace("../", "").is_empty())
        && target_dir.parent().is_some()
    {
        items.push(CompletionItem {
            kind: Some(CompletionItemKind::FOLDER),
            label: "../".to_string(),
            ..Default::default()
        });
    }

    // List all the folders and files in the target dir
    let Ok(mut entries) = read_dir(&target_dir).await else {
        return Ok(None);
    };
    while let Ok(Some(entry)) = entries.next_entry().await {
        let name = entry.file_name().to_string_lossy().to_string();

        let (kind, label) = if entry.path().is_dir() {
            (CompletionItemKind::FOLDER, [&name, "/"].concat())
        } else {
            (CompletionItemKind::FILE, name)
        };

        items.push(CompletionItem {
            kind: Some(kind),
            label,
            ..Default::default()
        });
    }

    Ok(Some(CompletionResponse::Array(items)))
}

/// Provide list of snippets
///
/// This is a better alternative to providing a `snippets.json` file with VSCode
/// extension because:
///
/// 1. Available to other LSP clients
/// 2. Can trigger on non-alphanumeric chars (e.g. ':')
/// 3. Can suggest snippet only if at start of line
/// 4. Can provide better, richer documentation
fn smd_snippets(line: &str, line_num: u32) -> Result<Option<CompletionResponse>, ResponseError> {
    const ITEMS: &[(&str, &str, &str, &str, &str)] = &[
        (
            "::: figure ",
            "::: figure ${1:label}\n\n${2:caption}\n\n$0\n\n:::",
            "Figure with a label and/or caption",
            "Figure",
            "Insert a `Figure` block, optionally with a label and caption,

```smd
::: figure 1

A caption for the image.

![](./image.png)

:::
```
",
        ),
        (
            "::: table ",
            "::: table ${1:label}\n\n${2:caption}\n\n$0\n\n:::",
            "Table with a label and/or caption",
            "Table",
            "Insert a `Table` block, optionally with a label and caption, e.g.

```smd
::: table 1

A caption for the table.

| Year | Count |
...

:::
```
",
        ),
        (
            "::: for ",
            "::: for ${1:x} in ${2:expr}\n\n$0\n\n:::",
            "Repeat a block of content",
            "For Block",
            "Content will be repeated for each value of variable in the expression, e.g.

```smd
::: for x in expr

Repeated for each value of
`x` in `expr`.

:::
```
",
        ),
        (
            "::: if ",
            "::: if ${1:expr}\n\n$0\n\n:::",
            "Activate content conditionally",
            "If Block",
            "Content will only be shown (and executed) if the expression evaluates to a truthy value,

```smd
::: if expr

Activated if `expr` is true.

:::
```
",
        ),
        (
            "::: if else",
            "::: if ${1:expr}\n\n$2\n\n::: else\n\n$0\n\n:::",
            "Activate content with fallback",
            "If Else Block",
            "Content will only be shown (and executed) if the expression evaluates to a truthy value, otherwise the fallback content will be shown,

```smd
::: if expr

Activated if `expr` is true.

::: else

Activated if `expr` is false.

:::
```
",
        ),
        (
            "::: if elif else",
            "::: if ${1:expr}\n\n$2\n\n::: elif ${3:expr}\n\n$4\n\n::: else\n\n$0\n\n:::",
            "Activate content alternatives",
            "If Elif Else Block",
            "Content will only be shown (and executed) in each clause if the expression is truthy,

```smd
::: if expr1

Activated if `expr1` is true.

::: elif expr2

Activated if `expr1` is false
and `expr2` is true.

::: else

Activated if all of the above
are false.

:::
```
",
        ),
        (
            "::: include ",
            "::: include ${0}",
            "Include content from another document",
            "Include",
            "Insert content from another file, e.g.

```smd
::: include some/other/file.md
```
"
        ),
    ];

    let items = ITEMS
        .iter()
        .filter(|(prefix, ..)| line.is_empty() || prefix.starts_with(line))
        .enumerate()
        .map(|(index, &(prefix, body, desc, heading, docs))| {
            CompletionItem {
                label: prefix.into(),
                label_details: Some(CompletionItemLabelDetails {
                    description: Some(desc.into()),
                    ..Default::default()
                }),
                detail: Some(heading.into()),
                documentation: Some(Documentation::MarkupContent(MarkupContent {
                    kind: MarkupKind::Markdown,
                    value: docs.into(),
                })),
                kind: Some(CompletionItemKind::SNIPPET),
                insert_text_format: Some(InsertTextFormat::SNIPPET),
                text_edit: Some(CompletionTextEdit::Edit(TextEdit {
                    // Replace the whole line with the snippet
                    range: Range {
                        start: Position {
                            line: line_num,
                            character: 0,
                        },
                        end: Position {
                            line: line_num,
                            character: u32::MAX,
                        },
                    },
                    new_text: body.into(),
                })),
                sort_text: Some(format!("{index:03}")),
                ..Default::default()
            }
        })
        .collect();

    Ok(Some(CompletionResponse::Array(items)))
}
