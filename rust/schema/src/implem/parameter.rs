use inflector::Inflector;

use stencila_codec_info::{lost_exec_options, lost_options};

use crate::{Parameter, Validator, prelude::*};

use super::validators::node_to_md;

impl HtmlAttribute for Parameter {}

impl HtmlCodec for Parameter {
    fn to_html(&self, context: &mut HtmlEncodeContext) {
        context.enter_elem("stencila-parameter");
        context.push_id(&self.id);
        context.enter_elem("label");
        context.push_attr("for", &self.name);
        context.push_text(&self.name.to_title_case());
        context.exit_elem();
        context.enter_elem("input");
        context.push_attr("name", &self.name);
        context.exit_elem();
        context.exit_elem();
    }
}

impl MarkdownCodec for Parameter {
    fn to_markdown(&self, context: &mut MarkdownEncodeContext) {
        context
            .enter_node(self.node_type(), self.node_id())
            .merge_losses(lost_options!(self, id))
            .merge_losses(lost_exec_options!(self));

        // If rendering, or format anything other than Stencila Markdown,
        // encode the current value, or default
        if matches!(context.format, Format::Llmd) {
            if let Some(value) = self.value.as_ref().or(self.options.default.as_ref()) {
                value.to_markdown(context);
            }

            context.exit_node();
            return;
        }

        context
            .push_str("&[")
            .push_prop_str(NodeProperty::Name, &self.name)
            .push_str("]");

        // Return early if no attributes to add
        if self.value.is_none()
            && self.options.default.is_none()
            && self.options.validator.is_none()
        {
            context.exit_node();
            return;
        }

        context.push_str("{");

        if let Some(validator) = &self.options.validator {
            use Validator::*;
            let name = match validator {
                ArrayValidator(..) => "array",
                BooleanValidator(..) => "bool",
                ConstantValidator(..) => "const",
                DateTimeValidator(..) => "datetime",
                DateValidator(..) => "date",
                DurationValidator(..) => "duration",
                EnumValidator(..) => "enum",
                IntegerValidator(..) => "int",
                NumberValidator(..) => "num",
                StringValidator(..) => "str",
                TimestampValidator(..) => "timestamp",
                TimeValidator(..) => "time",
                TupleValidator(..) => "tuple",
            };
            context.push_prop_str(NodeProperty::Validator, name);
        }

        if let Some(val) = &self.options.default {
            context
                .push_str(" def=")
                .push_prop_str(NodeProperty::Default, &node_to_md(val));
        }

        if let Some(validator) = &self.options.validator {
            context.push_prop_fn(NodeProperty::Validator, |context| {
                validator.to_markdown(context)
            });
        }

        context.push_str("}").exit_node();
    }
}
