//! Limits on the XML that is parsed
//!
//! JATS is decoded recursively, as it is parsed by `roxmltree`, so the nesting
//! of its elements determines how much stack is used, and overflowing the stack
//! aborts the process rather than returning an error. The XML is therefore
//! scanned, without recursion, before it is parsed.
//!
//! The parser limits how deeply entities are nested, but not how often one is
//! referred to by the content of the document. A small document can therefore
//! expand to a very large one, so the size it will have is limited as well.
//!
//! The scan follows the grammar of the parser. It does not validate the XML: at
//! anything that the parser would reject it stops, because the parser will not
//! get any further either.

use std::{collections::HashMap, fmt};

/// The maximum depth to which elements may be nested
///
/// The most deeply nested elements in published articles, which are usually in
/// MathML, are about 20 deep. This is low enough for decoding to fit in the 2 MiB
/// stack of a worker thread in an unoptimized build.
const MAX_DEPTH: usize = 100;

/// The number of times that entities may be nested within each other
///
/// The parser rejects any deeper nesting, and any entity that refers to itself.
const MAX_ENTITY_DEPTH: usize = 10;

/// The number of bytes that expanding entities may add to a document of any size
///
/// Entities in articles, if there are any, are for characters or short phrases.
/// A document that is larger than this may also be doubled in size by them.
const MAX_EXPANSION: usize = 1024 * 1024;

/// Check that XML is within the limits on what is decoded
pub fn check_limits(xml: &str) -> Result<(), XmlLimitError> {
    let (entities, content) = read_prolog(xml);
    let Extent { deepest, size, .. } = Extent::of(content, &measure_entities(&entities));

    if deepest > MAX_DEPTH {
        return Err(XmlLimitError::Depth(MAX_DEPTH));
    }

    let expansion = size.saturating_sub(content.len());
    let max_expansion = MAX_EXPANSION.max(xml.len());
    if expansion > max_expansion {
        return Err(XmlLimitError::Expansion(max_expansion));
    }

    Ok(())
}

/// A limit that some XML exceeds
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XmlLimitError {
    /// The depth to which elements may be nested
    Depth(usize),
    /// The number of bytes that entities may expand to
    Expansion(usize),
}

impl fmt::Display for XmlLimitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Depth(max) => write!(formatter, "XML elements are nested more than {max} deep"),
            Self::Expansion(max) => {
                write!(formatter, "XML entities expand to more than {max} bytes")
            }
        }
    }
}

impl std::error::Error for XmlLimitError {}

/// The extent of some XML content once the entities in it are expanded
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Extent {
    /// The depth of the most deeply nested element
    deepest: usize,
    /// The number of elements left open at the end of the content
    ///
    /// The value of an entity need not close the elements that it opens, in
    /// which case they contain what follows the reference to the entity.
    open: usize,
    /// The size of the content in bytes
    size: usize,
}

impl Extent {
    /// Measure some content, given the extent of each entity it may refer to
    fn of(content: &str, entities: &HashMap<&str, Extent>) -> Self {
        let mut extent = Self {
            size: content.len(),
            ..Default::default()
        };
        let mut rest = content;
        while let Some(index) = rest.find(['<', '&']) {
            rest = &rest[index..];
            let after = if let Some(reference) = rest.strip_prefix('&') {
                Some(extent.add_reference(reference, entities))
            } else if let Some(comment) = rest.strip_prefix("<!--") {
                after(comment, "-->")
            } else if let Some(cdata) = rest.strip_prefix("<![CDATA[") {
                after(cdata, "]]>")
            } else if let Some(instruction) = rest.strip_prefix("<?") {
                after(instruction, "?>")
            } else if let Some(tag) = rest.strip_prefix("</") {
                extent.open = extent.open.saturating_sub(1);
                Some(tag)
            } else {
                extent.add_start_tag(&rest[1..], entities)
            };
            let Some(after) = after else { break };
            rest = after;
        }
        extent
    }

    /// Add the entity referred to, returning what is after the `&`
    fn add_reference<'xml>(
        &mut self,
        reference: &'xml str,
        entities: &HashMap<&str, Extent>,
    ) -> &'xml str {
        // Stop at anything that can not be in a name, so that a run of `&`
        // is not searched repeatedly
        if let Some(end) = reference.find([';', '&', '<', '"', '\'', ' ', '\n'])
            && let Some(entity) = entities.get(&reference[..end])
        {
            self.deepest = self.deepest.max(self.open.saturating_add(entity.deepest));
            self.open = self.open.saturating_add(entity.open);
            self.size = self.size.saturating_add(entity.size);
        }
        reference
    }

    /// Add the element that a tag starts, returning what is after the tag
    fn add_start_tag<'xml>(
        &mut self,
        tag: &'xml str,
        entities: &HashMap<&str, Extent>,
    ) -> Option<&'xml str> {
        let mut rest = tag;
        loop {
            let index = rest.find(['>', '"', '\''])?;
            let (before, from) = rest.split_at(index);
            if let Some(after) = from.strip_prefix('>') {
                self.deepest = self.deepest.max(self.open.saturating_add(1));
                if !before.ends_with('/') {
                    self.open = self.open.saturating_add(1);
                }
                return Some(after);
            }

            let (value, after) = quoted(from)?;
            let mut value = value;
            while let Some((_, reference)) = value.split_once('&') {
                value = self.add_reference(reference, entities);
            }
            rest = after;
        }
    }
}

/// Get what is after the next occurrence of a delimiter, if there is one
fn after<'xml>(xml: &'xml str, delimiter: &str) -> Option<&'xml str> {
    xml.split_once(delimiter).map(|(_, after)| after)
}

/// Trim whitespace from the start of some XML
///
/// Only ASCII whitespace is whitespace in XML. Some other whitespace characters
/// are allowed in names.
fn trim_start(xml: &str) -> &str {
    xml.trim_start_matches(|char: char| char.is_ascii_whitespace())
}

/// Split XML that starts with a quote into what is quoted and what is after it
fn quoted(xml: &str) -> Option<(&str, &str)> {
    let quote = xml.chars().next()?;
    xml[1..].split_once(quote)
}

/// Read the entities declared before the content of an XML document
///
/// Returns the name and value of each entity, and the rest of the document.
fn read_prolog(xml: &str) -> (Vec<(&str, &str)>, &str) {
    let mut entities = Vec::new();
    let mut rest = xml;
    while let Some(index) = rest.find('<') {
        rest = &rest[index..];
        let after = if let Some(comment) = rest.strip_prefix("<!--") {
            after(comment, "-->")
        } else if let Some(instruction) = rest.strip_prefix("<?") {
            after(instruction, "?>")
        } else if let Some(doctype) = rest.strip_prefix("<!DOCTYPE") {
            read_doctype(doctype, &mut entities)
        } else {
            break;
        };
        let Some(after) = after else {
            return (entities, "");
        };
        rest = after;
    }
    (entities, rest)
}

/// Read the entities declared in a document type declaration, returning what is
/// after it
fn read_doctype<'xml>(
    doctype: &'xml str,
    entities: &mut Vec<(&'xml str, &'xml str)>,
) -> Option<&'xml str> {
    let mut rest = doctype;

    // The name, and any external identifiers
    loop {
        let index = rest.find(['>', '[', '"', '\''])?;
        rest = &rest[index..];
        if let Some(after) = rest.strip_prefix('>') {
            return Some(after);
        } else if let Some(subset) = rest.strip_prefix('[') {
            rest = subset;
            break;
        }
        rest = quoted(rest)?.1;
    }

    // The internal subset
    loop {
        rest = trim_start(rest);
        rest = if let Some(entity) = rest.strip_prefix("<!ENTITY") {
            read_entity(entity, entities)?
        } else if let Some(comment) = rest.strip_prefix("<!--") {
            after(comment, "-->")?
        } else if let Some(instruction) = rest.strip_prefix("<?") {
            after(instruction, "?>")?
        } else if let Some(declaration) = rest.strip_prefix("<!") {
            after(declaration, ">")?
        } else {
            return trim_start(rest.strip_prefix(']')?).strip_prefix('>');
        };
    }
}

/// Read an entity declaration, returning what is after it
///
/// The parser does not distinguish the names of parameter entities (which have
/// a `%` before their name) from those of others, so neither does this. An
/// external entity is not resolved, so has no value.
fn read_entity<'xml>(
    declaration: &'xml str,
    entities: &mut Vec<(&'xml str, &'xml str)>,
) -> Option<&'xml str> {
    let declaration = trim_start(declaration);
    let declaration = declaration
        .strip_prefix('%')
        .map_or(declaration, trim_start);
    let (name, mut rest) =
        declaration.split_at(declaration.find(|char: char| char.is_ascii_whitespace())?);
    rest = trim_start(rest);

    if rest.starts_with(['"', '\'']) {
        let (value, after) = quoted(rest)?;
        entities.push((name, value));
        rest = after;
    }

    loop {
        rest = &rest[rest.find(['>', '"', '\''])?..];
        if let Some(after) = rest.strip_prefix('>') {
            return Some(after);
        }
        rest = quoted(rest)?.1;
    }
}

/// Measure entities, whose values may refer to other entities
fn measure_entities<'xml>(entities: &[(&'xml str, &'xml str)]) -> HashMap<&'xml str, Extent> {
    let mut extents = HashMap::new();
    // Each pass accounts for another level of entities within entities
    for _ in 0..=MAX_ENTITY_DEPTH {
        let mut next = HashMap::with_capacity(entities.len());
        for (name, value) in entities {
            // The first declaration of an entity is the one that is used
            next.entry(*name)
                .or_insert_with(|| Extent::of(value, &extents));
        }
        if next == extents {
            break;
        }
        extents = next;
    }
    extents
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nested(tag: &str, depth: usize) -> String {
        let name = tag.split(' ').next().unwrap_or(tag);
        format!(
            "{}{}",
            format!("<{tag}>").repeat(depth),
            format!("</{name}>").repeat(depth)
        )
    }

    /// Check that a limit is reported for XML that the parser would accept
    fn exceeds(xml: &str) -> bool {
        check_limits(xml).is_err()
    }

    #[test]
    fn limits_nesting() {
        for tag in ["a", "a b='>'", "a b=\"/\"", "a b='1'\n"] {
            assert!(!exceeds(&nested(tag, MAX_DEPTH)), "{tag}");
            assert!(exceeds(&nested(tag, MAX_DEPTH + 1)), "{tag}");
        }

        // Many elements, that are not nested
        let siblings = "<b/><c d='/'>text</c>".repeat(1000);
        assert!(!exceeds(&format!("<a>{siblings}</a>")));

        // Markup that is not elements
        let not_elements = nested("a", MAX_DEPTH + 1);
        assert!(!exceeds(&format!("<a><![CDATA[{not_elements}]]></a>")));
        assert!(!exceeds(&format!("<a><!--{not_elements}--></a>")));
        assert!(!exceeds(&format!("<a><?pi {not_elements}?></a>")));
    }

    #[test]
    fn limits_nesting_after_markup_in_prolog() {
        let deep = nested("a", MAX_DEPTH + 1);
        for prolog in [
            "<?xml version=\"1.0\"?>\n<!-- <a --><?pi <!-- ?>",
            "<!DOCTYPE a>",
            "<!DOCTYPE a PUBLIC \"-//a [<!--\" '>'>",
            "<!DOCTYPE a [<!ELEMENT a ANY><!ATTLIST a b CDATA '<!--'> ]>",
            "<!DOCTYPE a [<!ENTITY e \"<!--\">]>",
            "<!DOCTYPE a [<!ENTITY e ']><![CDATA['><!-- ' --> <?pi \" ?>] >",
            "<!DOCTYPE a [<!ENTITY e \"</a></a></a>\"><!ENTITY f SYSTEM '>' NDATA g>]>",
        ] {
            assert!(exceeds(&format!("{prolog}{deep}")), "{prolog}");
            assert!(!exceeds(&format!("{prolog}<a></a>")), "{prolog}");
        }
    }

    #[test]
    fn limits_nesting_from_entities() {
        let half = nested("a", MAX_DEPTH / 2 + 1);
        for (declarations, content) in [
            // Elements within the value of an entity
            (
                format!("<!ENTITY e '{half}'>"),
                half.replacen("></a>", ">&e;</a>", 1),
            ),
            // ... of a parameter entity, which the parser resolves the same way
            (
                format!("<!ENTITY % e '{half}'>"),
                half.replacen("></a>", ">&e;</a>", 1),
            ),
            // ... of an entity within an entity, declared in either order
            (
                format!(
                    "<!ENTITY f '{}'><!ENTITY e '{half}'>",
                    half.replacen("></a>", ">&e;</a>", 1)
                ),
                "<a>&f;</a>".to_string(),
            ),
            // ... of the first of the declarations of an entity
            (
                format!("<!ENTITY e '{half}'><!ENTITY e ''>"),
                half.replacen("></a>", ">&e;</a>", 1),
            ),
            // ... of an entity with a Unicode space, which XML allows, in its name
            (
                format!("<!ENTITY e\u{1680} '{half}'>"),
                half.replacen("></a>", ">&e\u{1680};</a>", 1),
            ),
            // ... that are not closed within it
            (
                "<!ENTITY e '<a>'>".to_string(),
                format!("<a>{}</a>", "&e;".repeat(MAX_DEPTH)),
            ),
        ] {
            assert!(
                exceeds(&format!("<!DOCTYPE a [{declarations}]>{content}")),
                "{declarations}"
            );
        }

        // An entity that refers to itself is for the parser to reject
        assert!(!exceeds(
            "<!DOCTYPE a [<!ENTITY e '&e;'>]><a>&e;&undeclared;&amp;&#38;&</a>"
        ));
    }

    #[test]
    fn limits_expansion() {
        let document = |declarations: &str, content: &str| {
            format!("<!DOCTYPE a [{declarations}]><a>{content}</a>")
        };
        let kilobyte = format!("<!ENTITY k '{}'>", "k".repeat(1024));
        let megabyte = format!("{kilobyte}<!ENTITY m '{}'>", "&k;".repeat(1024));

        // Within the limit
        assert!(!exceeds(&document(
            "<!ENTITY e 'short'>",
            &"&e;".repeat(1000)
        )));
        assert!(!exceeds(&document(&kilobyte, &"&k;".repeat(1000))));

        // A large entity that is not referred to, or is only written about
        assert!(!exceeds(&document(&megabyte, "")));
        assert!(!exceeds(&document(
            &megabyte,
            "<![CDATA[&m;&m;]]><!--&m;&m;--><?pi &m;&m;?>&amp;m;"
        )));

        // In text, in attributes, and within other entities
        assert!(exceeds(&document(&kilobyte, &"&k;".repeat(1100))));
        assert!(exceeds(&document(
            &kilobyte,
            &format!("<b c='{}'/>", "&k;".repeat(1100))
        )));
        assert!(exceeds(&document(&megabyte, "&m;")));

        // Exponential expansion
        let laughs = (1..=9)
            .map(|level| {
                let previous = format!("&l{};", level - 1).repeat(100);
                format!("<!ENTITY l{level} '{previous}'>")
            })
            .collect::<String>();
        assert!(exceeds(&document(
            &format!("<!ENTITY l0 'ha'>{laughs}"),
            "&l9;"
        )));

        // A large document may be doubled in size, but no more than that
        let text = "x".repeat(2 * MAX_EXPANSION);
        let large = format!("<!ENTITY t '{text}'>");
        assert!(!exceeds(&document(&large, "&t;")));
        assert!(exceeds(&document(&large, "&t;&t;")));
    }
}
