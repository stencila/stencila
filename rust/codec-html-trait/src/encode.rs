use html_escape::{encode_safe_to_string, encode_single_quoted_attribute_to_string};
use stencila_codec_info::Losses;

use crate::HtmlCodec;

/// State shared by all nodes while encoding one fragment.
#[derive(Default)]
pub struct HtmlEncodeContext {
    output: String,
    attribute: Vec<u8>,
    elements: Vec<&'static str>,
    start_tag_open: bool,
    pub losses: Losses,
}

impl HtmlEncodeContext {
    pub fn finish(self) -> (String, Losses) {
        debug_assert!(self.elements.is_empty());
        (self.output, self.losses)
    }

    fn close_start_tag(&mut self) {
        if self.start_tag_open {
            self.output.push('>');
            self.start_tag_open = false;
        }
    }

    pub fn enter_elem(&mut self, name: &'static str) {
        self.close_start_tag();
        self.output.push('<');
        self.output.push_str(name);
        self.elements.push(name);
        self.start_tag_open = true;
    }

    pub fn exit_elem(&mut self) {
        let Some(name) = self.elements.pop() else {
            debug_assert!(false, "unmatched HTML end tag");
            return;
        };
        // Keep void elements readable by the XML indentation pass.
        if matches!(name, "br" | "hr" | "img" | "input") {
            debug_assert!(self.start_tag_open);
            self.output.push_str(" />");
            self.start_tag_open = false;
            return;
        }
        self.close_start_tag();
        self.output.push_str("</");
        self.output.push_str(name);
        self.output.push('>');
    }

    pub fn push_text(&mut self, text: &str) {
        self.close_start_tag();
        encode_safe_to_string(text, &mut self.output);
    }

    /// Hard breaks in prose have historically used the compact spelling.
    pub fn push_break(&mut self) {
        self.close_start_tag();
        self.output.push_str("<br/>");
    }

    pub fn push_bool_attr(&mut self, name: &str) {
        debug_assert!(self.start_tag_open);
        self.output.push(' ');
        self.output.push_str(name);
    }

    /// Names are supplied in their final HTML spelling by the renderer.
    pub fn push_attr(&mut self, name: &str, value: &str) {
        self.push_bool_attr(name);
        self.output.push_str("='");
        encode_single_quoted_attribute_to_string(value, &mut self.output);
        self.output.push('\'');
    }

    pub fn push_id(&mut self, id: &Option<String>) {
        if let Some(id) = id {
            self.push_attr("id", id);
        }
    }

    // Reuse one JSON buffer for structured attributes throughout the document.
    pub(crate) fn push_json_attr(
        &mut self,
        name: &str,
        write: &dyn Fn(&mut Vec<u8>) -> serde_json::Result<()>,
    ) {
        let mut bytes = std::mem::take(&mut self.attribute);
        bytes.clear();
        if write(&mut bytes).is_ok()
            && let Ok(json) = std::str::from_utf8(&bytes)
        {
            // Unwrap scalar strings (including enum variants), retaining JSON for lists.
            if json.starts_with('"')
                && let Ok(value) = serde_json::from_str::<String>(json)
            {
                self.push_attr(name, &value);
            } else {
                self.push_attr(name, json);
            }
        }
        self.attribute = bytes;
    }

    /// Omit the wrapper when the field emits no HTML, retaining any losses.
    pub fn push_slot(&mut self, tag: &'static str, name: &str, value: &dyn HtmlCodec) {
        self.close_start_tag();
        let start = self.output.len();
        self.enter_elem(tag);
        self.push_attr("slot", name);
        self.close_start_tag();
        let content = self.output.len();
        value.to_html(self);
        let empty = self.output.len() == content;
        self.exit_elem();
        if empty {
            self.output.truncate(start);
        }
    }
}
