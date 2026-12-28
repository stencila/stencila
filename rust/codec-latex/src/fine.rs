//! Translate Stencila extensions around Pandoc's LaTeX reader.

use std::collections::HashMap;

use stencila_codec::stencila_schema::{Block, Inline, VisitorMut, WalkControl};

use crate::{
    decode::{chunk, include_path, island},
    scan::{Item, items},
};

/// Pandoc can parse an island's contents, but cannot carry its options or
/// preserve arbitrary code inside a listings command. Use unique identifiers
/// for these nodes, then restore them after the surrounding text is parsed.
pub(super) struct Extensions {
    prefix: String,
    blocks: HashMap<String, Block>,
    expressions: HashMap<String, String>,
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
            expressions: HashMap::new(),
        }
    }

    pub fn transform(&mut self, latex: &str, style: &Option<String>) -> String {
        let mut output = String::new();
        let mut cursor = 0;
        for (start, end, item) in items(latex) {
            output.push_str(&latex[cursor..start]);
            match item {
                Item::Expr(code) => {
                    let marker = format!("{}expr{}", self.prefix, self.expressions.len());
                    output.push_str(&format!("\\lstinline[language=exec]{{{marker}}}"));
                    self.expressions.insert(marker, code.into());
                }
                Item::Input(source) => output.push_str(&format!(
                    "\\begin{{include}}{}\\end{{include}}",
                    include_path(source)
                )),
                Item::Appendix => output.push_str(r"\begin{appendix}\end{appendix}"),
                Item::Chunk(options, code) => {
                    let marker = format!("{}chunk{}", self.prefix, self.blocks.len());
                    output.push_str(&format!(
                        "\\begin{{lstlisting}}[exec]\n{marker}\n\\end{{lstlisting}}\n"
                    ));
                    self.blocks.insert(
                        marker,
                        Block::CodeChunk(chunk(options, code.trim_end_matches(['\n', '\r']))),
                    );
                }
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
            && let Some(code) = self.expressions.remove(expr.code.as_str())
        {
            expr.code = code.into();
        }
        WalkControl::Continue
    }
}
