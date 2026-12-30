use crate::{Text, prelude::*};

impl HtmlAttribute for Text {}

impl HtmlCodec for Text {
    fn to_html(&self, context: &mut HtmlEncodeContext) {
        context.enter_elem("span");
        context.push_id(&self.id);
        self.compilation_messages
            .push_html_attr(context, "data-compilation-messages");
        // Only prose turns newlines into hard breaks. Code preserves them.
        for (index, line) in self.value.split('\n').enumerate() {
            if index > 0 {
                context.push_break();
            }
            context.push_text(line);
        }
        context.exit_elem();
    }
}

impl Text {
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
