use crate::{Text, prelude::*};

impl Text {
    pub fn to_html_special(&self, context: &mut HtmlEncodeContext) -> String {
        use stencila_codec_html_trait::encode::elem;

        // A hard break is a newline in Text. Leave newlines in code alone.
        let (name, attrs, mut children) = self.to_html_parts(context);
        for text in &mut children {
            if text.contains('\n') {
                *text = text.replace('\n', "<br/>");
            }
        }
        elem(name, &attrs, &children)
    }

    pub fn to_value_string(&self) -> String {
        self.value.to_string()
    }
}

impl JatsCodec for Text {
    fn to_jats(&self, context: &mut JatsEncodeContext) {
        context.push_text(self.value.as_str());
    }
}

impl<S> From<S> for Text
where
    S: AsRef<str>,
{
    fn from(value: S) -> Self {
        Self::new(value.as_ref().to_owned())
    }
}

impl DomCodec for Text {
    fn to_dom(&self, context: &mut DomEncodeContext) {
        context.enter_node(self.node_type(), self.node_id());
        context.push_text(&self.value);
        context.exit_node();
    }
}

impl LatexCodec for Text {
    fn to_latex(&self, context: &mut LatexEncodeContext) {
        context
            .enter_node(self.node_type(), self.node_id())
            .property_fn(NodeProperty::Value, |context| {
                // Note use of escaping here
                context.escaped_str(&self.value);
            })
            .exit_node();
    }
}

impl MarkdownCodec for Text {
    fn to_markdown(&self, context: &mut MarkdownEncodeContext) {
        context
            .enter_node(self.node_type(), self.node_id())
            .push_prop_fn(NodeProperty::Value, |context| {
                if self.value.contains('\n') {
                    // Preserve hard breaks in prose without escaping newlines in code.
                    let value = self.value.replace('\n', "\\\n");
                    value.to_markdown(context);
                } else {
                    self.value.to_markdown(context);
                }
            })
            .exit_node();
    }
}
