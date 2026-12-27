use inflector::Inflector;

use stencila_codec_info::lost_options;

use crate::{Section, SectionType, prelude::*};

impl Section {
    pub fn to_html_special(&self, context: &mut HtmlEncodeContext) -> String {
        use stencila_codec_html_trait::encode::{attr, elem};

        context
            .losses
            .merge(lost_options!(self, authors, provenance));
        let mut id = self.id.as_deref().map(|id| attr("id", id));
        let tag = match &self.section_type {
            Some(SectionType::Main) => "main",
            Some(SectionType::Header) => "header",
            Some(SectionType::Footer) => "footer",
            Some(typ) => {
                if self.id.is_some() {
                    context.losses.add("Section.sectionType");
                }
                id.get_or_insert_with(|| attr("id", &typ.to_string().to_lowercase()));
                "section"
            }
            None => "section",
        };
        elem(tag, id.as_slice(), &[self.content.to_html(context)])
    }
}

impl LatexCodec for Section {
    fn to_latex(&self, context: &mut LatexEncodeContext) {
        context
            .enter_node(self.node_type(), self.node_id())
            .property_fn(NodeProperty::Content, |context| {
                self.content.to_latex(context)
            })
            .exit_node();
    }
}

impl MarkdownCodec for Section {
    fn to_markdown(&self, context: &mut MarkdownEncodeContext) {
        context
            .enter_node(self.node_type(), self.node_id())
            .merge_losses(lost_options!(self, id));

        if matches!(context.mode, MarkdownEncodeMode::Render)
            || !matches!(context.format, Format::Smd)
        {
            context
                .merge_losses(lost_options!(self, section_type))
                .push_prop_fn(NodeProperty::Content, |context| {
                    self.content.to_markdown(context)
                })
                .exit_node();

            return;
        }

        if let Some(section) = &self.section_type {
            context.push_colons().push_str(" ").push_prop_str(
                NodeProperty::SectionType,
                &section.to_string().to_kebab_case(),
            );
        } else {
            context.push_colons().push_str(" section");
        }

        context
            .push_str("\n\n")
            .push_prop_fn(NodeProperty::Content, |context| {
                self.content.to_markdown(context)
            })
            .push_colons()
            .newline()
            .exit_node()
            .newline();
    }
}
