//! Translate Stencila extensions around Pandoc's LaTeX reader.

use std::collections::HashMap;

use stencila_codec::stencila_schema::{Block, CodeExpression, Inline, VisitorMut, WalkControl};

use crate::{
    decode::{chunk, citation, include_path, island, print_bibliography, raw},
    scan::{Item, items},
};

/// Pandoc can parse an island's contents, but cannot carry its options or
/// preserve arbitrary code inside a listings command. Use unique identifiers
/// for these nodes, then restore them after the surrounding text is parsed.
pub(super) struct Extensions {
    prefix: String,
    blocks: HashMap<String, Block>,
    inlines: HashMap<String, Inline>,
}

impl Extensions {
    pub fn new(source: &str) -> Self {
        let mut prefix = String::from("stencila");
        while source.contains(&prefix) {
            prefix.push('x');
        }
        Self {
            prefix,
            blocks: HashMap::new(),
            inlines: HashMap::new(),
        }
    }

    fn inline(&mut self, inline: Inline) -> String {
        let marker = format!("{}inline{}", self.prefix, self.inlines.len());
        self.inlines.insert(marker.clone(), inline);
        format!("\\lstinline[language=exec]{{{marker}}}")
    }

    fn block(&mut self, block: Block) -> String {
        let marker = format!("{}block{}", self.prefix, self.blocks.len());
        self.blocks.insert(marker.clone(), block);
        format!("\\begin{{lstlisting}}[exec]\n{marker}\n\\end{{lstlisting}}\n")
    }

    pub fn transform(&mut self, latex: &str, style: &Option<String>) -> String {
        let mut output = String::new();
        let mut cursor = 0;
        for (start, end, item) in items(latex) {
            output.push_str(&latex[cursor..start]);
            match item {
                Item::Expr(code) => {
                    output.push_str(&self.inline(Inline::CodeExpression(CodeExpression {
                        code: code.into(),
                        ..Default::default()
                    })))
                }
                Item::Cite(name, first, second, keys) => {
                    if let Some(cite) = citation(name, first, second, keys) {
                        output.push_str(&self.inline(cite));
                    } else {
                        output.push_str(&latex[start..end]);
                    }
                }
                Item::PrintBibliography => {
                    output.push_str(&self.block(print_bibliography(&latex[start..end])))
                }
                // Pandoc consumes BibTeX directives without emitting blocks.
                Item::Bibtex => output.push_str(&self.block(raw(&latex[start..end]))),
                Item::Input(source) => output.push_str(&format!(
                    "\\begin{{include}}{}\\end{{include}}",
                    include_path(source)
                )),
                Item::Appendix => output.push_str(r"\begin{appendix}\end{appendix}"),
                // Pandoc turns a leading label into a separate empty paragraph.
                // Attach it to the same heading as the coarse reader does.
                Item::Heading(level, title, Some(id))
                    if latex[start..end].starts_with(r"\label") =>
                {
                    let command = match level {
                        1 => "section",
                        2 => "subsection",
                        _ => "subsubsection",
                    };
                    output.push_str(&format!("\\{command}{{{title}}}\\label{{{id}}}\n\n"));
                }
                Item::Chunk(options, code) => output.push_str(&self.block(Block::CodeChunk(
                    chunk(options, code.trim_end_matches(['\n', '\r'])),
                ))),
                Item::For(var, code, body) => output.push_str(&format!(
                    "\\begin{{for}}{{{var}}}{{{code}}}\n{}\\end{{for}}\n",
                    self.transform(body, style)
                )),
                Item::If(code, body) => output.push_str(&format!(
                    "\\begin{{if}}{{{code}}}\n{}\\end{{if}}\n",
                    self.transform(body, style)
                )),
                Item::Island(options, body) => {
                    let marker = format!("{}island{}", self.prefix, self.blocks.len());
                    self.blocks
                        .insert(marker.clone(), Block::Island(island(options, body, style)));
                    output.push_str(&format!(
                        "\\begin{{{marker}}}\n{}\\end{{{marker}}}\n",
                        self.transform(body, style)
                    ));
                }
                _ => output.push_str(&latex[start..end]),
            }
            cursor = end;
        }
        output.push_str(&latex[cursor..]);
        output
    }
}

impl VisitorMut for Extensions {
    fn visit_block(&mut self, block: &mut Block) -> WalkControl {
        match block {
            Block::StyledBlock(styled) => {
                if let Some(Block::Island(mut island)) = self.blocks.remove(styled.code.as_str()) {
                    island.content = std::mem::take(&mut styled.content);
                    *block = Block::Island(island);
                }
            }
            Block::CodeChunk(chunk) => {
                if let Some(original) = self.blocks.remove(chunk.code.as_str()) {
                    *block = original;
                }
            }
            _ => {}
        }
        WalkControl::Continue
    }

    fn visit_inline(&mut self, inline: &mut Inline) -> WalkControl {
        if let Inline::CodeExpression(expr) = inline
            && let Some(original) = self.inlines.remove(expr.code.as_str())
        {
            *inline = original;
        }
        WalkControl::Continue
    }
}
