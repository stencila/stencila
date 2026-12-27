use stencila_codec_info::{lost_options, lost_options_of};

use crate::{AudioObject, ImageObject, Inline, MediaObject, VideoObject, prelude::*};

macro_rules! html_attrs {
    ($type_name:literal, $object:expr, $context:expr, $($extra:ident),+) => {{
        use stencila_codec_html_trait::encode::attr;

        $context.losses.merge(lost_options!($object, work_type, doi, media_type));
        $context.losses.merge(super::utils::html_metadata_losses!(
            $type_name, $object, authors, provenance, bitrate, content_size, embed_url, $($extra),+
        ));

        let mut attrs = vec![attr("src", $object.content_url.as_str())];

        if let Some(id) = &$object.id {
            attrs.push(attr("id", id));
        }

        for (property, name, inlines) in [
            ("caption", "alt", &$object.caption),
            ("title", "title", &$object.title),
        ] {
            if let Some(inlines) = inlines {
                if inlines.iter().any(|inline| !matches!(inline, Inline::Text(_))) {
                    $context.losses.add_named_prop($type_name, property);
                }
                attrs.push(attr(name, &inlines.to_text()));
            }
        }

        attrs
    }};
}

/// Record a loss for every populated media object property that JATS media
/// encoding does not emit
///
/// `content_url`, `media_type` and `caption` are emitted; everything else,
/// including any type specific properties passed as extra field names, is not.
macro_rules! jats_media_losses {
    ($type_name:literal, $object:expr, $context:expr $(, $extra:ident)*) => {
        $context
            .merge_losses(lost_options!($object, id, doi, work_type))
            .merge_losses(lost_options_of!(
                $type_name,
                $object.options,
                alternate_names,
                description,
                identifiers,
                images,
                name,
                url,
                about,
                authors,
                provenance,
                contributors,
                editors,
                maintainers,
                comments,
                date_created,
                date_received,
                date_accepted,
                date_modified,
                date_published,
                funders,
                funded_by,
                genre,
                keywords,
                is_part_of,
                licenses,
                parts,
                publisher,
                bibliography,
                references,
                text,
                repository,
                path,
                commit,
                worktree_status,
                version,
                bitrate,
                content_size,
                embed_url
                $(, $extra)*
            ));
    };
}

fn encode_jats_media(
    context: &mut JatsEncodeContext,
    element: &str,
    content_url: &str,
    media_type: Option<&str>,
    default_mime_type: Option<&str>,
    caption: Option<&Vec<Inline>>,
) {
    context
        .enter_elem(element)
        .push_attr("xlink:href", content_url);

    let mut parts = media_type
        .into_iter()
        .flat_map(|media_type| media_type.split('/'));
    if let Some(mime_type) = parts.next().or(default_mime_type) {
        context.push_attr("mimetype", mime_type);
    }
    if let Some(mime_subtype) = parts.next() {
        context.push_attr("mime-subtype", mime_subtype);
    }
    if let Some(caption) = caption {
        let caption = caption.to_text();
        if !caption.trim().is_empty() {
            context
                .enter_elem("alt-text")
                .push_text(caption.trim())
                .exit_elem();
        }
    }
    context.exit_elem();
}

macro_rules! to_markdown {
    ($object:expr, $context:expr, $losses:expr) => {{
        // Determine whether this is block object or not BEFORE
        // encoding any inline properties (e.g. caption) otherwise
        // the context.content_type is overwritten
        let is_block = matches!($context.content_type, Some(ContentType::Block));

        // If a block media object, and encoding SMD, then indent if necessary
        // e.g. for sub-figures
        if is_block && matches!($context.format, Format::Smd) {
            $context.push_indent_less(1);
        }

        $context
            .enter_node($object.node_type(), $object.node_id())
            .merge_losses(lost_options!($object, id))
            .merge_losses($losses)
            .push_str("![");

        if let Some(caption) = &$object.caption {
            $context.push_prop_fn(NodeProperty::Caption, |context| {
                caption.to_markdown(context)
            });
        }

        $context
            .push_str("](")
            .push_prop_str(NodeProperty::ContentUrl, &$object.content_url);

        if let Some(title) = &$object.title {
            $context
                .push_str(" \"")
                .push_prop_fn(NodeProperty::Title, |context| title.to_markdown(context))
                .push_str("\"");
        }

        $context.push_str(")");

        if is_block {
            // If a block media object, then ensure newlines after it
            $context.newline().exit_node().newline();
        } else {
            $context.exit_node();
        }
    }};
}

impl JatsCodec for MediaObject {
    fn to_jats(&self, context: &mut JatsEncodeContext) {
        // It is necessary to have special JATS functions for these types
        // to split the `media_type` field into separate `mimetype` and `media-subtype`
        // attributes and to ensure `AudioObject` and `VideoObject` ad differentiated
        // through the `mimetype` attribute

        jats_media_losses!("MediaObject", self, context, title);
        encode_jats_media(
            context,
            "inline-media",
            &self.content_url,
            self.media_type.as_deref(),
            None,
            None,
        );
    }
}

impl AudioObject {
    pub fn to_html_special(&self, context: &mut HtmlEncodeContext) -> String {
        use stencila_codec_html_trait::encode::elem;

        let mut attrs = html_attrs!("AudioObject", self, context, transcript);
        attrs.push("controls".to_string());

        elem("audio", &attrs, &[])
    }
}

impl JatsCodec for AudioObject {
    fn to_jats(&self, context: &mut JatsEncodeContext) {
        jats_media_losses!("AudioObject", self, context, transcript);
        context.merge_losses(lost_options!(self, title));
        encode_jats_media(
            context,
            "inline-media",
            &self.content_url,
            self.media_type.as_deref(),
            Some("audio"),
            self.caption.as_ref(),
        );
    }
}

impl DomCodec for AudioObject {
    fn to_dom(&self, context: &mut DomEncodeContext) {
        context
            .enter_node(self.node_type(), self.node_id())
            .push_attr("content-url", &self.content_url);

        context
            .enter_elem("audio")
            .push_attr("src", &self.content_url)
            .push_attr_boolean("controls")
            .exit_elem();

        if let Some(title) = &self.title {
            context.push_slot_fn("span", "title", |context| title.to_dom(context));
        }

        if let Some(caption) = &self.caption {
            context.push_slot_fn("span", "caption", |context| caption.to_dom(context));
        }

        if let Some(authors) = &self.options.authors {
            context.push_slot_fn("span", "authors", |context| authors.to_dom(context));
        }

        context.exit_node();
    }
}

impl MarkdownCodec for AudioObject {
    fn to_markdown(&self, context: &mut MarkdownEncodeContext) {
        to_markdown!(self, context, lost_options!(self.options, transcript))
    }
}

impl ImageObject {
    /// Is the image a JSON or Javascript-based visualization
    pub fn is_viz(&self) -> bool {
        self.media_type
            .as_ref()
            .and_then(|media_type| Format::from_media_type(media_type).ok())
            .map(|format| format.is_viz())
            .unwrap_or(false)
    }

    pub fn to_html_special(&self, context: &mut HtmlEncodeContext) -> String {
        use stencila_codec_html_trait::encode::elem;

        elem(
            "img",
            &html_attrs!("ImageObject", self, context, thumbnail),
            &[],
        )
    }
}

impl JatsCodec for ImageObject {
    fn to_jats(&self, context: &mut JatsEncodeContext) {
        jats_media_losses!("ImageObject", self, context, thumbnail);
        context.merge_losses(lost_options!(self, title));
        // JATS names an image that stands on its own differently from one that
        // is part of a run of text
        let element = if context.in_block_content() {
            "graphic"
        } else {
            "inline-graphic"
        };
        encode_jats_media(
            context,
            element,
            &self.content_url,
            self.media_type.as_deref(),
            None,
            self.caption.as_ref(),
        );
    }
}

impl DomCodec for ImageObject {
    fn to_dom(&self, context: &mut DomEncodeContext) {
        context.enter_node(self.node_type(), self.node_id());

        let mut img = true;
        if let Some(media_type) = &self.media_type {
            context.push_attr("media-type", media_type);

            // Do not encode an <img> if media type is defined and not an image subtype
            // (e.g. a Plotly spec)
            if !media_type.starts_with("image/") {
                img = false
            }
        }

        // Encode the `content-url` attribute if not a DataURI
        // See <stencila-image-object> custom element for how this is used.
        // Do no put DataURIs into the `content-url` attribute since the custom element
        // can not use it and that would unnecessarily bloat HTML since it will be in <img>
        if !self.content_url.starts_with("data:") {
            context.push_attr("content-url", &self.content_url);
        }

        if img {
            // If the document image is not set yet, then set it
            if context.image().is_none() {
                context.set_image(&self.content_url);
            }

            // Not standalone, so just encode content URL as image (optimize for speed)
            context
                .enter_elem("img")
                .push_attr("src", &self.content_url)
                .exit_elem_void();
        }

        if let Some(title) = &self.title {
            context.push_slot_fn("span", "title", |context| title.to_dom(context));
        }

        if let Some(caption) = &self.caption {
            context.push_slot_fn("span", "caption", |context| caption.to_dom(context));
        }

        if let Some(authors) = &self.options.authors {
            context.push_slot_fn("span", "authors", |context| authors.to_dom(context));
        }

        context.exit_node();
    }
}

impl LatexCodec for ImageObject {
    fn to_latex(&self, context: &mut LatexEncodeContext) {
        if self.content_url.starts_with("data:") {
            context
                .enter_node(self.node_type(), self.node_id())
                .str(r"% Base64 encoded images are not supported. Use the --extract-media option")
                .exit_node();
        } else {
            context
                .enter_node(self.node_type(), self.node_id())
                .str(r"\includegraphics[width=\linewidth,keepaspectratio]{")
                .str(&self.content_url)
                .char('}')
                .exit_node();
        }
    }
}

impl MarkdownCodec for ImageObject {
    fn to_markdown(&self, context: &mut MarkdownEncodeContext) {
        to_markdown!(self, context, lost_options!(self.options, thumbnail))
    }
}

impl VideoObject {
    pub fn to_html_special(&self, context: &mut HtmlEncodeContext) -> String {
        use stencila_codec_html_trait::encode::elem;

        let mut attrs = html_attrs!("VideoObject", self, context, thumbnail, transcript);
        attrs.push("controls".to_string());

        elem("video", &attrs, &[])
    }
}

impl JatsCodec for VideoObject {
    fn to_jats(&self, context: &mut JatsEncodeContext) {
        jats_media_losses!("VideoObject", self, context, thumbnail, transcript);
        context.merge_losses(lost_options!(self, title));
        encode_jats_media(
            context,
            "inline-media",
            &self.content_url,
            self.media_type.as_deref(),
            Some("video"),
            self.caption.as_ref(),
        );
    }
}

impl DomCodec for VideoObject {
    fn to_dom(&self, context: &mut DomEncodeContext) {
        context
            .enter_node(self.node_type(), self.node_id())
            .push_attr("content-url", &self.content_url);

        context
            .enter_elem("video")
            .push_attr("src", &self.content_url)
            .push_attr_boolean("controls")
            .exit_elem();

        if let Some(title) = &self.title {
            context.push_slot_fn("span", "title", |context| title.to_dom(context));
        }

        if let Some(caption) = &self.caption {
            context.push_slot_fn("span", "caption", |context| caption.to_dom(context));
        }

        if let Some(authors) = &self.options.authors {
            context.push_slot_fn("span", "authors", |context| authors.to_dom(context));
        }

        context.exit_node();
    }
}

impl MarkdownCodec for VideoObject {
    fn to_markdown(&self, context: &mut MarkdownEncodeContext) {
        to_markdown!(
            self,
            context,
            lost_options!(self.options, thumbnail, transcript)
        )
    }
}
