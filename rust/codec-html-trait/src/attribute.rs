use serde::Serialize;

use crate::HtmlEncodeContext;

/// Attribute values are independent of the element used to render a node.
/// Scalars are unquoted, while lists retain JSON quoting for string items.
pub trait HtmlAttribute: Serialize {
    fn push_html_attr(&self, context: &mut HtmlEncodeContext, name: &str) {
        context.push_json_attr(name, &|bytes| self.write_html_json(bytes));
    }

    fn write_html_json(&self, bytes: &mut Vec<u8>) -> serde_json::Result<()> {
        serde_json::to_writer(bytes, self)
    }
}

impl HtmlAttribute for String {
    fn push_html_attr(&self, context: &mut HtmlEncodeContext, name: &str) {
        context.push_attr(name, self);
    }
}

impl HtmlAttribute for f64 {
    fn write_html_json(&self, bytes: &mut Vec<u8>) -> serde_json::Result<()> {
        // Preserve the schema's display spelling, including integral numbers.
        bytes.extend_from_slice(self.to_string().as_bytes());
        Ok(())
    }
}

impl HtmlAttribute for bool {}
impl HtmlAttribute for i64 {}
impl HtmlAttribute for u64 {}

impl<T: HtmlAttribute> HtmlAttribute for Option<T> {
    fn push_html_attr(&self, context: &mut HtmlEncodeContext, name: &str) {
        if let Some(value) = self {
            value.push_html_attr(context, name);
        }
    }
}

impl<T: HtmlAttribute> HtmlAttribute for Box<T> {
    fn push_html_attr(&self, context: &mut HtmlEncodeContext, name: &str) {
        self.as_ref().push_html_attr(context, name);
    }
}

impl<T: HtmlAttribute> HtmlAttribute for Vec<T> {
    fn write_html_json(&self, bytes: &mut Vec<u8>) -> serde_json::Result<()> {
        bytes.push(b'[');
        for (index, value) in self.iter().enumerate() {
            if index > 0 {
                bytes.push(b',');
            }
            value.write_html_json(bytes)?;
        }
        bytes.push(b']');
        Ok(())
    }
}
