//! Validation of MathML that is written to JATS as XML
//!
//! The MathML of a formula is a string, which may have been written by a person,
//! by a tool that produces HTML, or by whoever wrote the document that it was
//! decoded from. It is written to JATS as it is, rather than being escaped, so it
//! has to be checked that doing so gives well-formed XML, and that there is
//! nothing but MathML in it.

use roxmltree::{Document, Node};

use crate::limits::check_limits;

const MATHML: &str = "http://www.w3.org/1998/Math/MathML";

/// Get MathML as a single `<math>` element that can be written to JATS
///
/// Content that is not already within a `<math>` element is wrapped in one.
/// Returns `None` if the MathML can not be written to JATS because it is not
/// well-formed, or has elements in it, other than within a `<math>`, that are
/// not MathML.
pub fn mathml_element(mathml: &str) -> Option<String> {
    let mathml = mathml.trim();

    // Parse it with the namespaces that an encoded `<article>` declares. Markup
    // that closes the element it is within has nothing to open again after it,
    // because an XML document has only one root.
    let document = format!(
        "<math xmlns:mml=\"{MATHML}\" xmlns:xlink=\"http://www.w3.org/1999/xlink\">{mathml}</math>"
    );
    check_limits(&document).ok()?;
    let document = Document::parse(&document).ok()?;

    let children = document
        .root_element()
        .children()
        .filter(|child| {
            child.is_element()
                || child.is_text() && !child.text().unwrap_or_default().trim().is_empty()
        })
        .collect::<Vec<_>>();
    if children.is_empty()
        || !children
            .iter()
            .all(|child| child.is_text() || is_mathml(child))
    {
        return None;
    }

    Some(match children.as_slice() {
        [child] if child.tag_name().name() == "math" => mathml.to_string(),
        _ => format!("<mml:math>{mathml}</mml:math>"),
    })
}

/// Whether an element is MathML
///
/// A `<math>` element without a namespace is accepted because it is unambiguous,
/// and is how MathML is usually written within HTML.
fn is_mathml(node: &Node) -> bool {
    match node.tag_name().namespace() {
        Some(namespace) => namespace == MATHML,
        None => node.tag_name().name() == "math",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_mathml() {
        for mathml in [
            "<mml:math><mml:mi>x</mml:mi></mml:math>",
            "<math><mi>x</mi></math>",
            "<math xmlns=\"http://www.w3.org/1998/Math/MathML\"><mi>x</mi></math>",
            "<m:math xmlns:m=\"http://www.w3.org/1998/Math/MathML\"><m:mi>&lt;</m:mi></m:math>",
            "<!-- note --><mml:math><mml:mi>x</mml:mi></mml:math>",
        ] {
            assert_eq!(mathml_element(mathml).as_deref(), Some(mathml));
        }

        for mathml in ["<mml:mi>x</mml:mi>", "<mml:mi>x</mml:mi>=1", "x &amp; y"] {
            assert_eq!(
                mathml_element(mathml),
                Some(format!("<mml:math>{mathml}</mml:math>"))
            );
        }
    }

    #[test]
    fn rejects_other_content() {
        for mathml in [
            "",
            "x & y",
            "<mml:mi>x",
            "<mml:mo>&nbsp;</mml:mo>",
            "<other:mi>x</other:mi>",
            "<p>text</p>",
            "<mml:math></mml:math><p>text</p>",
            "</disp-formula><p>text</p><disp-formula>",
            "</math><math>",
            "<!DOCTYPE math>",
            "<mml:mi>\u{0}</mml:mi>",
        ] {
            assert_eq!(mathml_element(mathml), None, "{mathml}");
        }

        let deep = ["<mml:mrow>".repeat(100_000), "</mml:mrow>".repeat(100_000)].concat();
        assert_eq!(mathml_element(&deep), None);
    }
}
