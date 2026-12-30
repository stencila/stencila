//! Helper functions for encoding to HTML

use html_escape::{encode_safe, encode_single_quoted_attribute};
use inflector::Inflector;
use itertools::Itertools;

/// Generate an attribute from a raw string, including an explicitly empty value.
pub fn attr(name: &str, value: &str) -> String {
    prepared_attr(&name.to_kebab_case(), value)
}

/// Generated names have already been converted to kebab case.
pub(crate) fn prepared_attr(name: &str, value: &str) -> String {
    let value = encode_single_quoted_attribute(value);
    [name, "='", &value, "'"].concat()
}

/// Generated fields use JSON so arrays and objects can be nested. Only
/// unwrap JSON strings. An absent optional field produces no JSON at all.
pub fn json_attr(name: &str, value: &str) -> String {
    prepared_json_attr(&name.to_kebab_case(), value)
}

pub(crate) fn prepared_json_attr(name: &str, value: &str) -> String {
    if value.is_empty() {
        return String::new();
    }
    if value.starts_with('"')
        && let Ok(string) = serde_json::from_str::<String>(value)
    {
        return prepared_attr(name, &string);
    }
    prepared_attr(name, value)
}

/// Generate escaped HTML text
pub fn text(value: &str) -> String {
    encode_safe(value).to_string()
}

/// Generate a HTML element with given name, attributes and children
pub fn elem(name: &str, attrs: &[String], children: &[String]) -> String {
    if name.is_empty() {
        return String::new();
    }

    let attrs = attrs
        .iter()
        .filter(|attr| !attr.trim().is_empty())
        .join(" ");

    let space = if attrs.is_empty() { "" } else { " " };
    // Void elements have no end tag. The slash also keeps the output
    // readable by the XML formatter used for non-compact HTML.
    if matches!(name, "br" | "hr" | "img" | "input") {
        return format!("<{name}{space}{attrs} />");
    }
    let children = children.join("");
    format!("<{name}{space}{attrs}>{children}</{name}>")
}
