use std::path::{Path, PathBuf};

use itertools::Itertools;
use lightningcss::stylesheet::{ParserOptions, PrinterOptions, StyleSheet};
use tokio::fs::{create_dir_all, write};

use stencila_codec::{
    Codec, EncodeInfo, EncodeOptions, async_trait,
    eyre::{Result, eyre},
    stencila_format::Format,
    stencila_schema::{Node, NodeType},
};
use stencila_codec_dom_trait::{
    DomCodec as DomCodecTrait, DomEncodeContext,
    html_escape::{encode_double_quoted_attribute, encode_safe},
};
use stencila_codec_text_trait::to_text;
use stencila_node_media::{collect_media_with_paths, embed_media, extract_media_with_paths};
use stencila_themes::{Theme, ThemeType};
use stencila_web_dist::{Web, web_static_path};

// Re-export to_dom
pub use stencila_codec_dom_trait::to_dom;

/// A codec for DOM HTML
pub struct DomCodec;

#[async_trait]
impl Codec for DomCodec {
    fn name(&self) -> &str {
        "dom"
    }

    fn supports_to_format(&self, format: &Format) -> bool {
        matches!(format, Format::Dom | Format::Html)
    }

    async fn to_string(
        &self,
        node: &Node,
        options: Option<EncodeOptions>,
    ) -> Result<(String, EncodeInfo)> {
        if let Some(media) = options
            .as_ref()
            .and_then(|opts| opts.extract_media.as_ref())
        {
            let mut copy = node.clone();
            let assets = extract_media_with_paths(
                &mut copy,
                options.as_ref().and_then(|opts| opts.to_path.as_deref()),
                media,
            )?;
            let (html, mut info) = encode(&copy, options, None).await?;
            info.assets.extend(assets);
            Ok((html, info))
        } else if options
            .as_ref()
            .and_then(|opts| opts.embed_media)
            .unwrap_or_default()
        {
            let mut copy = node.clone();
            embed_media(
                &mut copy,
                options.as_ref().and_then(|opts| opts.from_path.as_deref()),
            )?;
            encode(&copy, options, None).await
        } else {
            encode(node, options, None).await
        }
    }

    async fn to_path(
        &self,
        node: &Node,
        path: &Path,
        options: Option<EncodeOptions>,
    ) -> Result<EncodeInfo> {
        let (node, collected_assets) = if let Some(media) = options
            .as_ref()
            .and_then(|opts| opts.collect_media.as_ref())
        {
            let mut copy = node.clone();
            let from_path = options.as_ref().and_then(|opts| opts.from_path.as_deref());
            let assets = collect_media_with_paths(&mut copy, from_path, path, media)?;
            (copy, assets)
        } else {
            (node.clone(), Vec::new())
        };

        let mut options = options.unwrap_or_default();
        if options.standalone.is_none() {
            options.standalone = Some(true);
        }
        if !options.embed_media.unwrap_or_default() && options.extract_media.is_none() {
            options.extract_media = Some(path.with_extension("media"));
        }
        if options.standalone == Some(true) && options.web_base.is_none() {
            let directory = path.with_extension("assets");
            Web::export(&directory)?;
            options.web_base = directory
                .file_name()
                .map(|name| name.to_string_lossy().into_owned());
        }
        options.to_path = Some(path.to_path_buf());

        let (html, mut info) = self.to_string(&node, Some(options)).await?;
        info.assets.extend(collected_assets);

        if let Some(parent) = path.parent() {
            create_dir_all(parent).await?;
        }
        write(&path, html).await?;

        Ok(info)
    }
}

/// Encode a node to DOM HTML with options
pub async fn encode(
    node: &Node,
    options: Option<EncodeOptions>,
    site: Option<String>,
) -> Result<(String, EncodeInfo)> {
    // Encode to DOM HTML
    let mut context = DomEncodeContext::new(
        options.as_ref().and_then(|opts| opts.view.as_deref()),
        options.as_ref().and_then(|opts| opts.render),
    );
    node.to_dom(&mut context);

    // Add the root attribute to the root node (the first opening tag)
    let mut node_html = context.content();
    if let Some(pos) = node_html.find('>') {
        node_html.insert_str(pos, " root");
    }

    // Get any CSS defined in the content (e.g. Tailwind usage, or raw CSS blocks)
    // This needs to be inserted at the top of the root node
    // (for diffing and Morphdom to work it can not go before)
    let css = context.css();
    if !css.is_empty() {
        let css = normalize_css(&css);
        if let Some(pos) = node_html.find('>') {
            node_html.insert_str(pos + 1, &["<style>", &css, "</style>"].concat());
        }
    }

    let standalone = site.is_some()
        || options
            .as_ref()
            .and_then(|options| options.standalone)
            .unwrap_or(false);
    let html = if !standalone {
        node_html
    } else {
        let node_type = node.node_type();

        let node_title = match node {
            Node::Article(article) => article.title.as_ref().map(to_text),
            _ => None,
        };

        let node_description = match node {
            Node::Article(article) => article.options.description.clone(),
            _ => None,
        };

        let mut extra_head = options
            .as_ref()
            .and_then(|options| options.alternates.clone())
            .iter()
            .flatten()
            .map(|(typ, path)| format!(r#"<link rel="alternate" type="{typ}" href="{path}" />"#))
            .join("\n    ");

        if let Some(image) = context.image().as_ref() {
            let base_url = options
                .as_ref()
                .and_then(|options| options.base_url.as_deref())
                .unwrap_or_default();
            extra_head.push_str(&format!(
                r#"<meta property="og:image" content="{}" />"#,
                encode_double_quoted_attribute(&format!("{base_url}/{image}"))
            ));
        };

        let extra_head = (!extra_head.is_empty()).then_some(extra_head);

        let web_base = options
            .as_ref()
            .and_then(|opts| opts.web_base.clone())
            .unwrap_or_else(web_static_path);

        // Get theme name from options
        let theme_name = options.as_ref().and_then(|options| options.theme.clone());

        // Get base path for theme resolution from options
        let theme_base_path = options
            .as_ref()
            .and_then(|opts| opts.from_path.as_ref())
            .and_then(|path| path.parent())
            .map(PathBuf::from);

        // Resolve theme if theme_name is not "none"
        let themed = theme_name.as_deref() != Some("none");
        let theme = if themed {
            stencila_themes::get(theme_name, theme_base_path)
                .await
                .ok()
                .flatten()
        } else {
            None
        };

        let view = options
            .as_ref()
            .and_then(|options| options.view.as_deref())
            .unwrap_or("static");

        standalone_html(
            String::new(),
            node_type,
            node_title,
            node_description,
            extra_head,
            node_html,
            web_base,
            themed,
            theme.as_ref(),
            view,
            site,
        )
        .await
    };

    let compact = options
        .as_ref()
        .and_then(|options| options.compact)
        .unwrap_or(true);
    let html = match compact {
        true => html,
        false => indent_html(&html)?,
    };

    Ok((html, EncodeInfo::none()))
}

/// Generate standalone DOM HTML for a document with theme and view
///
/// This is exposed as a public function for use by the `stencila-server` crate
/// (and elsewhere) so that there is a single, optimized implementation.
///
/// When `themed` is true, base CSS and view CSS are always loaded. The optional
/// `theme` provides additional overrides on top of base. When `themed` is false,
/// no styling is applied (used when theme is explicitly set to "none").
#[allow(clippy::too_many_arguments)]
pub async fn standalone_html(
    doc_id: String,
    node_type: NodeType,
    node_title: Option<String>,
    node_description: Option<String>,
    extra_head: Option<String>,
    node_html: String,
    web_base: String,
    themed: bool,
    theme: Option<&Theme>,
    view: &str,
    site: Option<String>,
) -> String {
    let title = node_title.as_ref().map_or_else(
        || "Stencila Document".to_string(),
        |title| encode_safe(&title).to_string(),
    );

    // Check if heading numbering is enabled in theme
    let heading_numbering_attr = theme
        .and_then(|t| {
            t.computed_variable("heading-numbering")
                .and_then(|v| v.as_str().map(|s| s.to_string()))
        })
        .filter(|v| v == "decimal")
        .map(|v| format!(r#" data-heading-numbering="{v}""#))
        .unwrap_or_default();

    // Convert theme to (type, content/name, display_name)
    // Tuple elements: (ThemeType, String, Option<String>)
    //   - String: For builtin it's the theme name, for user/workspace it's the CSS content
    //   - Option<String>: Display name (for user themes, the actual theme name)
    let theme = theme.map(|resolved| match resolved.r#type {
        ThemeType::Builtin => {
            // For builtin themes, pass the name
            (
                ThemeType::Builtin,
                resolved
                    .name
                    .clone()
                    .unwrap_or_else(|| "stencila".to_string()),
                None,
            )
        }
        ThemeType::User => {
            // For user themes, pass the CSS content and the display name
            (
                ThemeType::User,
                resolved.content.clone(),
                resolved.name.clone(),
            )
        }
        ThemeType::Workspace => {
            // For workspace themes, pass the CSS content (no display name)
            (ThemeType::Workspace, resolved.content.clone(), None)
        }
    });

    let mut html = format!(
        r#"<!doctype html>
<html lang="en"{heading_numbering_attr}>
  <head>
    <title>{title}</title>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <meta property="og:type" content="{node_type}" />
    <link rel="icon" type="image/png" href="{web_base}/images/favicon.png">"#
    );

    // OpenGraph Title
    if let Some(title) = &node_title {
        let escaped = encode_double_quoted_attribute(title);
        html.push_str(&format!(
            r#"
    <meta property="og:title" content="{escaped}" />"#,
        ))
    }

    // HTML and OpenGraph description
    if let Some(description) = &node_description {
        let escaped = encode_double_quoted_attribute(description);
        html.push_str(&format!(
            r#"
    <meta property="description" content="{escaped}" />
    <meta property="og:description" content="{escaped}" />"#,
        ))
    }

    // View fonts
    if view != "none" {
        html.push_str(r#"
    <link rel="preconnect" href="https://fonts.googleapis.com" crossorigin>
    <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
    <link href="https://fonts.googleapis.com/css2?family=Inter:ital,opsz,wght@0,14..32,300..700;1,14..32,300..700&family=IBM+Plex+Mono:ital,wght@0,400;0,500;0,600;1,400&display=swap" rel="stylesheet">"#)
    }

    // Color scheme initialization
    if view != "none" {
        html.push_str(&format!(
            r#"
    <script type="module" src="{web_base}/themes/init.js"></script>"#
        ))
    }

    // View CSS
    if view != "none" && themed {
        html.push_str(&format!(
            r#"
    <link rel="stylesheet" type="text/css" href="{web_base}/views/{view}.css">"#
        ))
    }

    // Site or view Javascript
    let js = if site.is_some() {
        format!(
            r#"
    <script type="module" src="{web_base}/site.js"></script>"#
        )
    } else if view != "none" {
        format!(
            r#"
    <script type="module" src="{web_base}/views/{view}.js"></script>"#
        )
    } else {
        String::new()
    };
    html.push_str(&js);

    // Base theme CSS (always loaded when themed)
    // This provides foundational styles that all themes build upon
    if themed {
        html.push_str(&format!(
            r#"
    <link rel="stylesheet" type="text/css" href="{web_base}/themes/base.css">"#
        ));
    }

    // Theme CSS
    // Always include a theme link when themed (for client-side theme switching)
    // For user/workspace themes, also inject a style tag that takes precedence
    if let Some((theme_type, theme_data, _display_name)) = &theme {
        match theme_type {
            ThemeType::Builtin => {
                // Use link tag for builtin themes (data-theme-link enables client-side switching)
                html.push_str(&format!(
                    r#"
    <link data-theme-link rel="stylesheet" type="text/css" href="{web_base}/themes/{theme_data}.css">"#
                ));
            }
            ThemeType::User | ThemeType::Workspace => {
                // Include a disabled link to a builtin theme
                // (enables switching to builtin themes from client)
                html.push_str(&format!(
                    r#"
    <link data-theme-link rel="stylesheet" type="text/css" href="{web_base}/themes/base.css" disabled>"#
                ));

                // Also inject the custom theme CSS (takes precedence when active)
                let theme_type_str = match theme_type {
                    ThemeType::Workspace => "workspace",
                    ThemeType::User => "user",
                    _ => "custom",
                };
                html.push_str(&format!(
                    r#"
    <style data-theme-style data-theme-type="{theme_type_str}">{theme_data}</style>"#
                ));
            }
        }
    } else if themed {
        // No override theme resolved — base theme is sufficient
        // Include a disabled link for client-side theme switching
        html.push_str(&format!(
            r#"
    <link data-theme-link rel="stylesheet" type="text/css" href="{web_base}/themes/base.css" disabled>"#
        ));
    }

    // Add meta tags with theme information for client-side theme switching
    if let Some((theme_type, theme_data, display_name)) = &theme {
        let theme_type_str = match theme_type {
            ThemeType::Builtin => "builtin",
            ThemeType::Workspace => "workspace",
            ThemeType::User => "user",
        };
        html.push_str(&format!(
            r#"
    <meta name="stencila-initial-theme-type" content="{theme_type_str}">"#
        ));

        // For builtin themes, use theme_data (the name)
        // For user themes, use display_name if available
        // For workspace themes, use "workspace"
        let theme_name = match theme_type {
            ThemeType::Builtin => theme_data.as_str(),
            ThemeType::User => display_name.as_deref().unwrap_or("user"),
            ThemeType::Workspace => "workspace",
        };
        html.push_str(&format!(
            r#"
    <meta name="stencila-initial-theme-name" content="{theme_name}">"#
        ));
    }

    // Extra <head> tags
    if let Some(extra_head) = extra_head {
        html.push_str(&extra_head);
    }

    // Build the view-wrapped content
    let content = if view == "none" {
        node_html
    } else if view_includes_node_html(view) {
        format!(
            r#"<stencila-{view}-view view={view} doc={doc_id} type={node_type}>{node_html}</stencila-{view}-view>"#
        )
    } else {
        format!(
            r#"<stencila-{view}-view view={view} doc={doc_id} type={node_type}></stencila-{view}-view>"#
        )
    };

    // Build the body
    let body = if let Some(site) = site {
        site.replace("<!--MAIN CONTENT-->", &content)
    } else {
        ["<body>", &content, "</body>"].concat()
    };
    html.push_str(&body);

    html.push_str("</html>");

    html
}

/// Whether the view custom element should include the rendered node HTML.
fn view_includes_node_html(view: &str) -> bool {
    view != "edit"
}

/// Indent HTML
///
/// Originally based on https://gist.github.com/lwilli/14fb3178bd9adac3a64edfbc11f42e0d
fn indent_html(html: &str) -> Result<String> {
    use quick_xml::{
        Reader, Writer,
        events::{BytesText, Event},
    };

    let mut reader = Reader::from_str(html);
    let mut writer = Writer::new_with_indent(Vec::new(), ' ', 2);
    let mut text = String::new();

    loop {
        let event = reader.read_event().map_err(|error| {
            eyre!(
                "Error at position {}: {error:?}\n{html}",
                reader.buffer_position()
            )
        })?;
        // Entity references are separate events. Trim only the edges of the
        // entire text run so spaces around escaped markup survive indentation.
        match event {
            Event::Text(value) => text.push_str(value.as_ref()),
            Event::GeneralRef(reference) => {
                text.push('&');
                text.push_str(reference.as_ref());
                text.push(';');
            }
            event => {
                let trimmed = text.trim_matches([' ', '\t', '\r', '\n']);
                if !trimmed.is_empty() {
                    writer.write_event(Event::Text(BytesText::from_escaped(trimmed)))?;
                }
                text.clear();
                if matches!(event, Event::Eof) {
                    break;
                }
                writer.write_event(event)?;
            }
        }
    }

    Ok(String::from_utf8(writer.into_inner())?)
}

/// Normalize and minify CSS
fn normalize_css(css: &str) -> String {
    StyleSheet::parse(css, ParserOptions::default())
        .map(|stylesheet| {
            stylesheet
                .to_css(PrinterOptions {
                    minify: true,
                    ..Default::default()
                })
                .map(|result| result.code)
                .unwrap_or_else(|_| css.to_string())
        })
        .unwrap_or_else(|_| css.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn standalone_for_view(view: &str) -> String {
        standalone_html(
            "doc1".to_string(),
            NodeType::Article,
            None,
            None,
            None,
            "<stencila-article root>Test</stencila-article>".to_string(),
            "/~static".to_string(),
            false,
            None,
            view,
            None,
        )
        .await
    }

    #[tokio::test]
    async fn edit_view_does_not_include_rendered_node_html() {
        let html = standalone_for_view("edit").await;

        assert!(html.contains(
            r#"<stencila-edit-view view=edit doc=doc1 type=Article></stencila-edit-view>"#
        ));
        assert!(!html.contains("<stencila-article"));
    }

    #[tokio::test]
    async fn static_view_includes_rendered_node_html() {
        let html = standalone_for_view("static").await;

        assert!(html.contains(
            r#"<stencila-static-view view=static doc=doc1 type=Article><stencila-article root>Test</stencila-article></stencila-static-view>"#
        ));
    }
}
