use base64::{Engine as _, engine::general_purpose::STANDARD};
use jupyter_protocol::{ExecutionCount, Media, MediaType};
use nbformat::v4::{ExecuteResult, Output};
use serde_json::{Map, Value};
use stencila_codec::{
    Losses,
    stencila_schema::{ImageObject, Node, Primitive},
};
use stencila_codec_dom::to_dom;

/// Convert a Jupyter [`Media`] to a Stencila [`Node`]
pub(super) fn node_from_media(media: Media, losses: &mut Losses) -> Node {
    // MIME bundles are unordered. Prefer plots, then images, then structured data.
    if media.content.len() > 1 {
        losses.add("Output.alternativeRepresentations");
    }
    let preferred = media.content.into_iter().min_by(|a, b| {
        media_priority(a.mime_type())
            .cmp(&media_priority(b.mime_type()))
            .then_with(|| a.mime_type().cmp(b.mime_type()))
    });
    if let Some(media) = preferred {
        let mime = media.mime_type().to_owned();
        match media {
            MediaType::Plotly(value)
            | MediaType::VegaLiteV2(value)
            | MediaType::VegaLiteV3(value)
            | MediaType::VegaLiteV4(value)
            | MediaType::VegaLiteV5(value)
            | MediaType::VegaLiteV6(value)
            | MediaType::VegaV3(value)
            | MediaType::VegaV4(value)
            | MediaType::VegaV5(value) => {
                return image_object_from_value(&mime, &value);
            }
            MediaType::Svg(value)
            | MediaType::Png(value)
            | MediaType::Jpeg(value)
            | MediaType::Gif(value) => {
                return Node::ImageObject(ImageObject {
                    media_type: Some(mime.clone()),
                    content_url: image_data_uri(&mime, &value),
                    ..Default::default()
                });
            }
            MediaType::Plain(value) => return Node::String(value),
            MediaType::Html(value)
            | MediaType::Latex(value)
            | MediaType::Javascript(value)
            | MediaType::Markdown(value) => {
                losses.add("Output.mediaType");
                return Node::String(value);
            }
            MediaType::Json(value)
            | MediaType::GeoJson(value)
            | MediaType::WidgetView(value)
            | MediaType::WidgetState(value)
            | MediaType::Vdom(value)
            | MediaType::Other((_, value)) => {
                if mime != "application/json" {
                    losses.add("Output.mediaType");
                }
                if let Ok(primitive) = serde_json::from_value::<Primitive>(value) {
                    return primitive.into();
                }
            }
            _ => {}
        }
    }
    losses.add("Output.data");
    Node::String("Unhandled media type".into())
}

pub(super) fn media_priority(media: &str) -> usize {
    const PREFERENCE: &[&str] = &[
        "application/vnd.plotly.v1+json",
        "application/vnd.vegalite.v6+json",
        "application/vnd.vegalite.v5+json",
        "application/vnd.vegalite.v4+json",
        "application/vnd.vegalite.v3+json",
        "application/vnd.vegalite.v2+json",
        "application/vnd.vega.v5+json",
        "application/vnd.vega.v4+json",
        "application/vnd.vega.v3+json",
        "image/svg+xml",
        "image/png",
        "image/jpeg",
        "image/gif",
        "application/json",
        "application/geo+json",
        "text/plain",
        "text/markdown",
        "text/html",
        "text/latex",
        "application/javascript",
    ];
    PREFERENCE
        .iter()
        .position(|mime| *mime == media)
        .unwrap_or(PREFERENCE.len())
}

/// Convert a Stencila [`Node`] to a Jupyter [`Output`]
pub(super) fn node_to_output(node: &Node, execution_count: usize) -> Output {
    Output::ExecuteResult(ExecuteResult {
        data: Media {
            content: node_to_media_types(node),
        },
        execution_count: ExecutionCount::new(execution_count),
        metadata: Default::default(),
    })
}

/// Convert a Stencila [`Node`] to a vector of [`MediaType`]s
///
/// This function returns multiple media type representations for rich display in Jupyter.
/// Each frontend chooses its preferred format from the MIME bundle.
fn node_to_media_types(node: &Node) -> Vec<MediaType> {
    let mut media_types = Vec::new();

    // Handle each node type with appropriate media representations
    match node {
        // Primitive types: prioritize plain text for readability, add JSON for roundtripping
        Node::Null(null) => {
            media_types.push(MediaType::Plain(null.to_string()));
        }
        Node::Boolean(bool) => {
            media_types.push(MediaType::Plain(bool.to_string()));
        }
        Node::Integer(int) => {
            media_types.push(MediaType::Plain(int.to_string()));
        }
        Node::UnsignedInteger(uint) => {
            media_types.push(MediaType::Plain(uint.to_string()));
        }
        Node::Number(num) => {
            media_types.push(MediaType::Plain(num.to_string()));
        }
        Node::String(string) => {
            media_types.push(MediaType::Plain(string.clone()));
        }

        // Date/Time types: use plain text ISO format, add JSON
        Node::Date(date) => {
            media_types.push(MediaType::Plain(date.to_string()));
        }
        Node::DateTime(datetime) => {
            media_types.push(MediaType::Plain(datetime.to_string()));
        }
        Node::Time(time) => {
            media_types.push(MediaType::Plain(time.to_string()));
        }
        Node::Timestamp(timestamp) => {
            media_types.push(MediaType::Plain(timestamp.to_string()));
        }
        Node::Duration(duration) => {
            media_types.push(MediaType::Plain(duration.to_string()));
        }

        // Media object: because these tend to be large, only encode a
        // single media type (rather than say HTML and JSON)
        Node::ImageObject(image_object) => {
            media_types.push(image_object_to_media_type(image_object));
        }
        Node::AudioObject(_audio_object) => {
            // TODO: Add native audio media type if supported by jupyter_protocol
            media_types.push(MediaType::Html(to_dom(node)));
        }
        Node::VideoObject(_video_object) => {
            // TODO: Add native video media type if supported by jupyter_protocol
            media_types.push(MediaType::Html(to_dom(node)));
        }

        // Math expressions: use LaTeX for native rendering
        Node::MathBlock(math_block) => {
            media_types.push(MediaType::Latex(math_block.code.to_string()));
            media_types.push(MediaType::Html(to_dom(node)));
        }
        Node::MathInline(math_inline) => {
            media_types.push(MediaType::Latex(math_inline.code.to_string()));
            media_types.push(MediaType::Html(to_dom(node)));
        }

        // All other types: provide HTML and JSON
        _ => {
            media_types.push(MediaType::Html(to_dom(node)));
        }
    }

    if !matches!(
        node,
        Node::ImageObject(_) | Node::AudioObject(_) | Node::VideoObject(_)
    ) {
        add_json_media_type(&mut media_types, node);
    }

    media_types
}

/// Add a JSON media type representation of a node to the media types vector
fn add_json_media_type(media_types: &mut Vec<MediaType>, node: &Node) {
    if let Ok(value) = serde_json::to_value(node) {
        media_types.push(MediaType::Json(value));
    }
}

/// Create a Stencila [`ImageObject`] from a JSON value
fn image_object_from_value(media_type: &str, value: &Value) -> Node {
    Node::ImageObject(ImageObject {
        media_type: Some(media_type.into()),
        content_url: serde_json::to_string(value).unwrap_or_default(),
        ..Default::default()
    })
}

/// Convert a Stencila [`ImageObject`] to a Jupyter [`MediaType`]
fn image_object_to_media_type(image_object: &ImageObject) -> MediaType {
    let url = &image_object.content_url;

    let data = image_data(url);
    let media_type = image_object
        .media_type
        .as_deref()
        .or_else(|| data.map(|(mime, _)| mime))
        .unwrap_or("image/png");
    let payload = data.map_or(url.as_str(), |(_, payload)| payload);

    // Deserialize a visualization spec to a JSON value
    let json_value = || -> Value {
        serde_json::from_str(url)
            .ok()
            .filter(|value: &Value| value.is_object())
            .unwrap_or_else(|| Value::Object(Map::new()))
    };

    match media_type {
        "application/vnd.plotly.v1+json" => MediaType::Plotly(json_value()),
        "application/vnd.vegalite.v2+json" => MediaType::VegaLiteV2(json_value()),
        "application/vnd.vegalite.v3+json" => MediaType::VegaLiteV3(json_value()),
        "application/vnd.vegalite.v4+json" => MediaType::VegaLiteV4(json_value()),
        "application/vnd.vegalite.v5+json" => MediaType::VegaLiteV5(json_value()),
        "application/vnd.vegalite.v6+json" => MediaType::VegaLiteV6(json_value()),
        "application/vnd.vega.v3+json" => MediaType::VegaV3(json_value()),
        "application/vnd.vega.v4+json" => MediaType::VegaV4(json_value()),
        "application/vnd.vega.v5+json" => MediaType::VegaV5(json_value()),
        "image/svg+xml" if data.is_some() => {
            match STANDARD
                .decode(payload)
                .ok()
                .and_then(|bytes| String::from_utf8(bytes).ok())
            {
                Some(svg) => MediaType::Svg(svg),
                None => MediaType::Plain(url.clone()),
            }
        }
        "image/svg+xml" => MediaType::Svg(url.clone()),
        "image/jpeg" => MediaType::Jpeg(payload.into()),
        "image/gif" => MediaType::Gif(payload.into()),
        _ => MediaType::Png(payload.into()),
    }
}

pub(super) fn image_data(url: &str) -> Option<(&str, &str)> {
    url.strip_prefix("data:")?.split_once(";base64,")
}

pub(super) fn image_data_uri(mime: &str, payload: &str) -> String {
    if mime == "image/svg+xml" {
        format!("data:{mime};base64,{}", STANDARD.encode(payload))
    } else {
        format!("data:{mime};base64,{payload}")
    }
}
