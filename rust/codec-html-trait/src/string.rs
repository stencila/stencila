use crate::{HtmlCodec, HtmlEncodeContext, encode::text};

impl HtmlCodec for String {
    fn to_html(&self, _context: &mut HtmlEncodeContext) -> String {
        text(self)
    }

    fn to_html_parts(&self, _context: &mut HtmlEncodeContext) -> (&str, Vec<String>, Vec<String>) {
        unreachable!("should not be called for a string")
    }

    fn push_html_attr(
        &self,
        _context: &mut HtmlEncodeContext,
        attrs: &mut Vec<String>,
        name: &str,
    ) {
        // A standalone string needs HTML escaping only. Nested strings still use JSON.
        attrs.push(crate::encode::prepared_attr(name, self));
    }

    fn to_html_attr(&self, _context: &mut HtmlEncodeContext) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}
