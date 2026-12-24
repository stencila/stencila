//! JATS encoding shared by `MathInline` and `MathBlock`

use stencila_codec_jats_trait::mathml::mathml_element;

use crate::prelude::*;

/// Whether a math language is TeX, which JATS writes as `<tex-math>`
fn is_tex(language: &str) -> bool {
    matches!(
        language.trim().to_lowercase().as_str(),
        "tex" | "latex" | "texmath" | "tex-math"
    )
}

/// Whether a math language is MathML, which JATS writes as `<mml:math>`
fn is_mathml(language: &str) -> bool {
    matches!(language.trim().to_lowercase().as_str(), "mathml" | "mml")
}

/// The JATS elements that the math of a formula is emitted as
///
/// JATS states math as MathML, as TeX, or as both within `<alternatives>`, so
/// that is how it is written rather than putting the source in an attribute that
/// only Stencila can read.
pub(super) struct JatsMath<'math> {
    tex: Option<&'math str>,
    mathml: Option<String>,
    /// Whether the code is fully recoverable from the elements
    is_recoverable: bool,
    /// Whether there is compiled MathML that is not able to be emitted
    is_mathml_lost: bool,
}

impl<'math> JatsMath<'math> {
    /// Determine how to emit the `code` of a formula, and any MathML compiled
    /// from it
    pub fn new(code: &'math str, math_language: Option<&str>, mathml: Option<&str>) -> Self {
        let code = code.trim();
        let language = math_language.map(str::trim).unwrap_or_default();

        // MathML compiled from the code is an alternative representation of it,
        // not a replacement, so it is only the whole of the math when the code
        // is MathML itself
        let tex = (is_tex(language) && !code.is_empty()).then_some(code);
        let code_mathml = is_mathml(language).then(|| mathml_element(code)).flatten();
        let is_recoverable = code.is_empty() || tex.is_some() || code_mathml.is_some();

        let mathml = mathml.filter(|mathml| code_mathml.is_none() && !mathml.trim().is_empty());
        let compiled_mathml = mathml.and_then(mathml_element);

        Self {
            tex,
            is_recoverable,
            is_mathml_lost: mathml.is_some() && compiled_mathml.is_none(),
            mathml: code_mathml.or(compiled_mathml),
        }
    }

    /// Whether the code is fully recoverable from the elements emitted
    ///
    /// It is not for a language that JATS has no element for, such as AsciiMath,
    /// or for MathML that is not valid, so the caller keeps the source in
    /// attributes of Stencila's own instead.
    pub fn is_recoverable(&self) -> bool {
        self.is_recoverable
    }

    /// Emit the content of a `<disp-formula>` or `<inline-formula>`
    ///
    /// `mathml_loss` is the label of the loss recorded for compiled MathML that
    /// is not valid, and so is not emitted.
    pub fn encode(&self, mathml_loss: &str, context: &mut JatsEncodeContext) {
        let alternatives = self.mathml.is_some() && self.tex.is_some();
        if alternatives {
            context.enter_elem("alternatives");
        }
        if let Some(tex) = self.tex {
            context.enter_elem("tex-math").push_text(tex).exit_elem();
        }
        if let Some(mathml) = &self.mathml {
            context.push_xml(mathml);
        }
        if alternatives {
            context.exit_elem();
        }
        if self.is_mathml_lost {
            context.add_loss(mathml_loss);
        }
    }
}
