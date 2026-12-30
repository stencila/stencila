//! HTML encoding shared by the schema and HTML codec.

mod attribute;
mod encode;

pub use attribute::HtmlAttribute;

pub use encode::HtmlEncodeContext;
pub use stencila_codec_html_derive::HtmlCodec;
use stencila_codec_info::Losses;

/// Append HTML to the document's output buffer.
pub trait HtmlCodec {
    fn to_html(&self, context: &mut HtmlEncodeContext);
}

/// Encode a node as an HTML fragment and report any losses.
pub fn to_html(node: &impl HtmlCodec) -> (String, Losses) {
    let mut context = HtmlEncodeContext::default();
    node.to_html(&mut context);
    context.finish()
}

impl HtmlCodec for String {
    fn to_html(&self, context: &mut HtmlEncodeContext) {
        context.push_text(self);
    }
}

impl<T: HtmlCodec> HtmlCodec for Box<T> {
    fn to_html(&self, context: &mut HtmlEncodeContext) {
        self.as_ref().to_html(context);
    }
}

impl<T: HtmlCodec> HtmlCodec for Option<T> {
    fn to_html(&self, context: &mut HtmlEncodeContext) {
        if let Some(value) = self {
            value.to_html(context);
        }
    }
}

impl<T: HtmlCodec> HtmlCodec for Vec<T> {
    fn to_html(&self, context: &mut HtmlEncodeContext) {
        for value in self {
            value.to_html(context);
        }
    }
}

macro_rules! scalar {
    ($ty:ty, $tag:literal) => {
        impl HtmlCodec for $ty {
            fn to_html(&self, context: &mut HtmlEncodeContext) {
                context.enter_elem($tag);
                context.push_text(&self.to_string());
                context.exit_elem();
            }
        }
    };
}

scalar!(bool, "stencila-boolean");
scalar!(i64, "stencila-integer");
scalar!(u64, "stencila-unsigned-integer");
scalar!(f64, "stencila-number");
