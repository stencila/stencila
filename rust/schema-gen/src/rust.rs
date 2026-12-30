//! Generation of Rust types from Stencila Schema

use std::{
    collections::{HashMap, HashSet},
    fs::read_dir,
    path::{Path, PathBuf},
};

use eyre::{Context, Report, Result, bail};
use futures::future::try_join_all;
use inflector::Inflector;
use itertools::Itertools;
use strum::IntoEnumIterator;
use tokio::fs::{create_dir_all, remove_file, write};

use crate::{
    schema::{Items, ItemsRef, ProptestLevel, Schema, Type, Value},
    schemas::Schemas,
};

/// Comment to place at top of a files to indicate it is generated
const GENERATED_COMMENT: &str = "// Generated file; do not edit. See `schema-gen` crate.";

/// Modules that should not be generated
const NO_GENERATE_MODULE: &[&str] = &[
    "Array",
    "Boolean",
    "Integer",
    "Null",
    "Number",
    "Object",
    "String",
    "UnsignedInteger",
];

/// Types that should not derive `ReadNode` because they need special, manual implementations
/// because they are union types with variants of different Automerge types
/// (and so are not easily handled in derive macros)
const NO_READ_NODE: &[&str] = &[
    "Inline",
    "IntegerOrString",
    "Node",
    "Primitive",
    "PropertyValueOrString",
    "StringOrNumber",
    "StringPatchOrPrimitive",
    "ThingVariantOrString",
];

/// Unit variant enums for which PartialOrd, Ord should not be implement
/// (usually because it is manually implemented)
const NO_ORD: &[&str] = &["ExecutionStatus"];

/// Properties that are boxed to avoid recursive types or reduce the size of structs
///
/// Note that properties that are not "core" do not need to be boxed because they
/// will be in the `Options` struct for the type and thus are already boxed.
const BOX_PROPERTIES: &[&str] = &[
    "ArrayValidator.contains",
    "ArrayValidator.items_validator",
    "CallArgument.default",
    "CallArgument.value",
    "CodeExpression.output",
    "ConstantValidator.value",
    "Excerpt.source",
    "GraphGap.source",
    "GraphNode.node",
    "SuggestionBlock.execution_duration",
    "SuggestionBlock.execution_ended",
    "SuggestionInline.execution_duration",
    "SuggestionInline.execution_ended",
    "ListItem.item",
    "ModifyOperation.value",
    "Parameter.default",
    "Parameter.value",
    "PublicationIssue.is_part_of",
    "PublicationVolume.is_part_of",
    "Reference.is_part_of",
];

const KEYWORDS: &[&str; 52] = &[
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "union", "use",
    "where", "while", // STRICT, 2018
    "async", "await", "dyn", // RESERVED, 2015
    "abstract", "become", "box", "do", "final", "macro", "override", "priv", "typeof", "unsized",
    "virtual", "yield", "try",
];

/// If the input is a Rust keyword then escape it so it is valid Rust code
fn escape_keyword(input: &str) -> String {
    if KEYWORDS.contains(&input) {
        format!("r#{input}")
    } else {
        input.to_string()
    }
}

fn has_jats_element(schema: &Schema) -> bool {
    schema
        .jats
        .as_ref()
        .is_some_and(|jats| jats.derive && jats.elem.is_some())
}

// Include the derives and every rendered property attribute, including
// aliases, custom deserializers, strip scopes, and feature-gated defaults.
type OptionsOwners = HashMap<(String, String), String>;

impl Schemas {
    /// Generate Rust modules for each schema
    #[allow(clippy::print_stderr)]
    pub async fn rust(&self) -> Result<()> {
        eprintln!("Generating Rust types");

        let dest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../schema/src");
        let dest = dest
            .canonicalize()
            .context(format!("can not find directory `{}`", dest.display()))?;

        let types = dest.join("types");
        if types.exists() {
            for file in read_dir(&types)?.flatten() {
                let path = file.path();

                if NO_GENERATE_MODULE.contains(
                    &path
                        .file_name()
                        .expect("should have filename")
                        .to_string_lossy()
                        .strip_suffix(".rs")
                        .expect("should have suffix")
                        .to_pascal_case()
                        .as_str(),
                ) {
                    continue;
                }

                remove_file(&path).await?
            }
        } else {
            create_dir_all(&types).await?;
        }

        // Render in a deterministic order so identical options always refer to
        // the same definition. Keep nodes that encode a JATS element distinct:
        // their codec reports losses using the options struct's name.
        let mut options = HashMap::new();
        let mut writes = Vec::new();
        for schema in self.schemas.values().sorted_by_key(|schema| {
            let name = schema.title.as_deref().unwrap_or_default();
            (!has_jats_element(schema), name.len(), name)
        }) {
            if let Some((path, source)) = Self::rust_module(&types, schema, &mut options)? {
                writes.push(write(path, source));
            }
        }
        try_join_all(writes).await?;

        // Create an types.rs which export types from all modules (including those
        // that are not generated)
        let modules = read_dir(&types)
            .context(format!("unable to read directory `{}`", types.display()))?
            .flatten()
            .map(|entry| {
                entry
                    .path()
                    .file_name()
                    .expect("should have filename")
                    .to_string_lossy()
                    .strip_suffix(".rs")
                    .expect("should have suffix")
                    .to_string()
            })
            .sorted()
            // Escape after sorting to ignore any `r#` prefix in escaped name
            .map(|name| escape_keyword(&name))
            .collect_vec();
        let mods = modules
            .iter()
            .map(|module| format!("mod {module};"))
            .join("\n");
        let uses = modules
            .iter()
            .map(|module| format!("pub use {module}::*;"))
            .join("\n");

        // Export all types from one file
        write(
            dest.join("types.rs"),
            format!(
                r#"{GENERATED_COMMENT}
{mods}

{uses}
"#
            ),
        )
        .await?;

        //  Create an enum with unit variants for each node type
        let nodes = self
            .schemas
            .get("Node")
            .and_then(|schema| schema.any_of.as_ref())
            .expect("should always exist");

        let node_types = nodes
            .iter()
            .filter_map(|schema| schema.r#ref.as_ref())
            .map(|title| format!("    {title},"))
            .join("\n");

        let creative_work_types = self
            .schemas
            .get("CreativeWorkVariant")
            .and_then(|schema| schema.any_of.as_ref())
            .expect("should always exist")
            .iter()
            .filter_map(|schema| schema.r#ref.as_ref())
            .join("|");

        let block_types = self
            .schemas
            .get("Block")
            .and_then(|schema| schema.any_of.as_ref())
            .expect("should always exist")
            .iter()
            .filter_map(|schema| schema.r#ref.as_ref())
            .join("|");

        let inline_types = self
            .schemas
            .get("Inline")
            .and_then(|schema| schema.any_of.as_ref())
            .expect("should always exist")
            .iter()
            .filter_map(|schema| schema.r#ref.as_ref())
            .join("|");

        let primitive_types = self
            .schemas
            .get("Primitive")
            .and_then(|schema| schema.any_of.as_ref())
            .expect("should always exist")
            .iter()
            .filter_map(|schema| schema.r#ref.as_ref())
            .join("|");

        let nodes = nodes
            .iter()
            .filter_map(|schema| schema.r#ref.clone())
            .collect_vec();
        let nicks_to_types = self
            .schemas
            .iter()
            .filter_map(|(title, schema)| {
                if !nodes.contains(title) {
                    return None;
                }
                let nick = match &schema.nick {
                    Some(nick) => nick.to_string(),
                    None => title.to_lowercase().chars().take(3).collect(),
                };
                Some(format!(r#"            "{nick}" => {title},"#))
            })
            .join("\n");

        write(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../node-type/src/node_type.rs"),
            format!(
                r#"{GENERATED_COMMENT}

use eyre::{{bail, Report}};
use serde::{{Deserialize, Serialize}};
use strum::{{Display, EnumIter, EnumString}};

use stencila_node_id::NodeId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Display, EnumString, EnumIter)]
pub enum NodeType {{
{node_types}

    /// Special node type for configuration structs
    Config
}}

impl NodeType {{
    /// Is the node type a creative work type?
    pub fn is_creative_work(&self) -> bool {{
        use NodeType::*;
        matches!(self, {creative_work_types})
    }}

    /// Is the node type a block content type?
    pub fn is_block(&self) -> bool {{
        use NodeType::*;
        matches!(self, {block_types})
    }}

    /// Is the node type an inline content type?
    pub fn is_inline(&self) -> bool {{
        use NodeType::*;
        matches!(self, {inline_types})
    }}

    /// Is the node type a primitive type?
    pub fn is_primitive(&self) -> bool {{
        use NodeType::*;
        matches!(self, {primitive_types})
    }}
}}

impl TryFrom<&NodeId> for NodeType {{
    type Error = Report;

    #[forbid(unreachable_patterns)]
    fn try_from(value: &NodeId) -> Result<Self, Self::Error> {{
        use NodeType::*;
        Ok(match value.nick() {{
{nicks_to_types}
            nick => bail!("Unknown node nick `{{nick}}`")
        }})
    }}
}}
"#
            ),
        )
        .await?;

        //  Create an enum with unit variants for each node property
        let node_properties = self
            .schemas
            .iter()
            .flat_map(|(.., schema)| schema.properties.keys())
            .cloned()
            .collect::<HashSet<String>>()
            .iter()
            .sorted()
            .filter(|&name| name != "type")
            .map(|name| {
                let mut name = name.to_pascal_case();
                if name.ends_with("ID") {
                    name.pop();
                    name.push('d');
                }
                format!("    {name}")
            })
            .join(",\n");
        write(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../node-type/src/node_property.rs"),
            format!(
                r#"{GENERATED_COMMENT}

use serde::{{Serialize, Deserialize}};
use strum::{{EnumString, Display}};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Display, EnumString, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[strum(serialize_all = "camelCase")]
pub enum NodeProperty {{
{node_properties},
}}
"#
            ),
        )
        .await?;

        //  Create a mapping between node type and node properties
        let node_type_properties = self
            .schemas
            .iter()
            .filter(|(.., schema)| {
                !schema.r#abstract && schema.is_object() && !schema.properties.is_empty()
            })
            .map(|(title, schema)| {
                let properties = schema
                    .properties
                    .iter()
                    .filter(|(name, ..)| *name != "type")
                    .map(|(name, ..)| {
                        let mut name = name.to_pascal_case();
                        if name.ends_with("ID") {
                            name.pop();
                            name.push('d');
                        }
                        format!("NodeProperty::{name}")
                    })
                    .join(", ");

                format!("NodeType::{title} => vec![{properties}]")
            })
            .join(",\n        ");
        write(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../node-type/src/node_type_properties.rs"),
            format!(
                r#"{GENERATED_COMMENT}

use crate::node_type::NodeType;
use crate::node_property::NodeProperty;

pub(crate) fn node_type_properties(node_type: &NodeType) -> Vec<NodeProperty> {{
    match node_type {{
        {node_type_properties},
        _ => Vec::new()
    }}
}}

"#
            ),
        )
        .await?;

        // Create a mapping between node type and the properties reported for it by
        // the generated `InspectType` implementation. Comparing this to
        // `node_type_properties` above is how a newly generated schema field that is
        // invisible to introspection is caught.
        let inspect_declared = self
            .schemas
            .iter()
            .filter(|(.., schema)| {
                !schema.r#abstract && schema.is_object() && !schema.properties.is_empty()
            })
            .map(|(title, ..)| {
                format!("NodeType::{title} => <{title} as InspectType>::declared_properties()")
            })
            .join(",\n        ");
        write(
            dest.join("inspect_declared.rs"),
            format!(
                r#"{GENERATED_COMMENT}

use stencila_node_type::NodeType;

use crate::inspect::{{InspectType, PropertyDecl}};
use crate::types::*;

/// The properties that the generated `InspectType` implementation reports for a
/// node type
///
/// Returns `None` for node types that are not schema objects, such as the primitive
/// node types.
pub fn inspect_declared_properties(node_type: NodeType) -> Option<Vec<PropertyDecl>> {{
    Some(match node_type {{
        {inspect_declared},
        _ => return None
    }})
}}
"#
            ),
        )
        .await?;

        Ok(())
    }

    /// Generate a Rust module for a schema
    fn rust_module(
        dest: &Path,
        schema: &Schema,
        owners: &mut OptionsOwners,
    ) -> Result<Option<(PathBuf, String)>> {
        let Some(title) = &schema.title else {
            bail!("Schema has no title");
        };

        if NO_GENERATE_MODULE.contains(&title.as_str()) || schema.r#abstract {
            return Ok(None);
        }

        if schema.any_of.is_some() {
            Self::rust_any_of(dest, schema)?;
        } else if schema.r#type.is_none() {
            return Self::rust_object(dest, title, schema, owners);
        } else {
            bail!("Schema {title} was not translated to Rust")
        }

        Ok(None)
    }

    /// Generate a Rust type for a schema
    ///
    /// Returns the name of the type and whether:
    ///  - it is an array
    ///  - it is a type (rather than an enum variant)
    fn rust_type(dest: &Path, schema: &Schema) -> Result<(String, bool, bool)> {
        let result = if let Some(r#type) = &schema.r#type {
            match r#type {
                Type::Array => {
                    let items = match &schema.items {
                        Some(Items::Ref(inner)) => inner.r#ref.to_string(),
                        Some(Items::Type(inner)) => inner.r#type.to_string().to_pascal_case(),
                        Some(Items::AnyOf(inner)) => {
                            let schema = Schema {
                                any_of: Some(inner.any_of.clone()),
                                ..Default::default()
                            };
                            Self::rust_type(dest, &schema)?.0
                        }
                        Some(Items::List(inner)) => {
                            let schema = Schema {
                                any_of: Some(inner.clone()),
                                ..Default::default()
                            };
                            Self::rust_type(dest, &schema)?.0
                        }
                        None => "Unhandled".to_string(),
                    };
                    (items, true, true)
                }
                _ => (r#type.to_string(), false, true),
            }
        } else if let Some(r#ref) = &schema.r#ref {
            (r#ref.to_string(), false, true)
        } else if schema.any_of.is_some() {
            (Self::rust_any_of(dest, schema)?, false, true)
        } else if let Some(title) = &schema.title {
            (title.to_string(), false, true)
        } else if let Some(r#const) = &schema.r#const {
            (Self::rust_value(r#const), false, false)
        } else {
            ("Unhandled".to_string(), false, true)
        };

        Ok(result)
    }

    /// Generate a Rust `struct` for an object schema with `properties`
    ///
    /// Returns the module path and source for a pending write.
    fn rust_object(
        dest: &Path,
        title: &String,
        schema: &Schema,
        owners: &mut OptionsOwners,
    ) -> Result<Option<(PathBuf, String)>> {
        let module = title.to_snake_case();

        let path = dest.join(format!("{module}.rs"));
        if path.exists() {
            return Ok(None);
        }

        let description = schema
            .description
            .as_ref()
            .unwrap_or(title)
            .trim_end_matches('\n')
            .replace('\n', "\n/// ")
            .to_string();

        let mut attrs = vec![
            // skip_serializing_none has to come before derives
            "#[skip_serializing_none]".to_string(),
        ];

        // Construct list of traits to derive for the struct
        let mut derives = vec![
            "Debug",
            "SmartDefault",
            "Clone",
            "PartialEq",
            "Serialize",
            "Deserialize",
            "InspectNode",
            "ProbeNode",
            "StripNode",
            "WalkNode",
            "WriteNode",
        ];

        if !NO_READ_NODE.contains(&title.as_str()) {
            derives.push("ReadNode");
        }

        let derive_patch = schema
            .patch
            .as_ref()
            .map(|spec| spec.derive)
            .unwrap_or(true);
        if derive_patch {
            derives.push("PatchNode");
        }

        // Codec derives
        {
            if schema.dom.as_ref().map(|spec| spec.derive).unwrap_or(true) {
                derives.push("DomCodec");
            }

            derives.push("HtmlCodec");

            if schema.jats.as_ref().map(|spec| spec.derive).unwrap_or(true) {
                derives.push("JatsCodec");
            }

            if schema
                .latex
                .as_ref()
                .map(|spec| spec.derive)
                .unwrap_or(true)
            {
                derives.push("LatexCodec");
            }

            if schema
                .markdown
                .as_ref()
                .map(|spec| spec.derive)
                .unwrap_or(true)
            {
                derives.push("MarkdownCodec");
            }

            if schema.text.as_ref().map(|spec| spec.derive).unwrap_or(true) {
                derives.push("TextCodec");
            }
        }

        // Decode the boxed options alongside the core fields. This visitor starts
        // from Default, so retain Serde's derive for nonstandard schema defaults.
        let direct = schema
            .properties
            .values()
            .any(|p| !p.is_required && !p.is_core)
            && schema.properties.values().all(|p| p.default.is_none());
        if direct {
            derives.retain(|name| *name != "Deserialize");
        }
        // Options may be shared by nodes with generated and handwritten renderers.
        let derive_html = schema.html.as_ref().is_none_or(|html| html.derive);
        let options_derives = format!("#[derive({})]", derives.join(", "));
        let derive_index = attrs.len();
        if !derive_html {
            derives.retain(|name| *name != "HtmlCodec");
        }
        attrs.push(format!("#[derive({})]", derives.join(", ")));

        // Add serde related attributes
        attrs.push("#[serde(rename_all = \"camelCase\")]".to_string());

        // Add proptest related attributes
        if let Some(proptest) = &schema.proptest {
            attrs.push(String::from(
                r#"#[cfg_attr(feature = "proptest", derive(Arbitrary))]"#,
            ));

            let mut modifiers = None;
            for level in ProptestLevel::iter() {
                if let Some(mods) = proptest.get(&level) {
                    modifiers = Some(mods);
                };

                let Some(mods) = modifiers else { continue };

                let mut args = Vec::new();
                if let Some(filter) = &mods.filter {
                    args.push(format!("filter = r#\"{filter}\"#"));
                }
                if args.is_empty() {
                    continue;
                }

                attrs.push(format!(
                    r#"#[cfg_attr(feature = "proptest-{level}", proptest({args}))]"#,
                    args = args.join(",")
                ));
            }
        }

        // Clone attrs for options before adding display & codec related attrs
        let mut options_attrs = attrs.clone();
        options_attrs[derive_index] = options_derives;
        if direct {
            attrs.push("#[derive(DeserializeNode)]".to_string());
            // Options also support standalone deserialization.
            options_attrs.push("#[derive(Deserialize, DeserializeOptions)]".to_string());
        }

        // Add attributes for displaying name
        attrs.push("#[derive(derive_more::Display)]".to_string());
        attrs.push(format!("#[display(\"{title}\")]"));

        // Add a #[patch(...)] attribute for main struct if it has authors that is a Vec<Author>
        if derive_patch {
            let mut args = Vec::new();

            if let Some(authors) = schema.properties.get("authors")
                && let Some(Items::Ref(ItemsRef { r#ref })) = &authors.items
                && r#ref == "Author"
            {
                let authors_on = if authors.is_required || authors.is_core {
                    r#"authors_on = "self""#
                } else {
                    r#"authors_on = "options""#
                }
                .to_string();
                args.push(authors_on);

                if let Some(authors_take) = schema.patch.as_ref().and_then(|options| {
                    options
                        .take_authors
                        .then(|| "authors_take = true".to_string())
                }) {
                    args.push(authors_take)
                }
            }

            if let Some(options) = &schema.patch
                && let Some(apply_with) = &options.apply_with
            {
                args.push(format!(r#"apply_with = "{apply_with}""#));
            }

            if !args.is_empty() {
                attrs.push(format!("#[patch({})]", args.join(", ")));
            }
        }

        // Add #[dom] attribute for main struct if necessary
        if let Some(spec) = &schema.dom
            && spec.derive
            && let Some(elem) = &spec.elem
        {
            attrs.push(format!(r#"#[dom(elem = "{elem}")]"#));
        }

        // Add #[html] attribute for main struct if necessary
        if let Some(html) = &schema.html
            && html.derive
        {
            let mut args = Vec::new();

            if let Some(elem) = &html.elem {
                args.push(format!("elem = \"{elem}\""));
            }
            if !html.attrs.is_empty() {
                args.push(format!(
                    "attribs({})",
                    html.attrs
                        .iter()
                        .map(|(name, value)| format!(
                            "{name} = \"{value}\"",
                            name = name.replace('-', "__").replace(':', "_")
                        ))
                        .join(", ")
                ));
            }

            attrs.push(format!("#[html({})]", args.join(", ")));
        }

        // Add #[jats] attribute for main struct if necessary
        if let Some(jats) = &schema.jats
            && jats.derive
        {
            let mut args = Vec::new();

            if let Some(elem) = &jats.elem {
                args.push(format!("elem = \"{elem}\""));
            }
            if !jats.attrs.is_empty() {
                args.push(format!(
                    "attribs({})",
                    jats.attrs
                        .iter()
                        .map(|(name, value)| format!(
                            "{name} = \"{value}\"",
                            name = name.replace('-', "__").replace(':', "_")
                        ))
                        .join(", ")
                ));
            }
            if !args.is_empty() {
                attrs.push(format!("#[jats({})]", args.join(", ")));
            }
        }

        // Add #[latex] attribute for main struct if necessary
        if let Some(latex) = &schema.latex
            && latex.derive
        {
            let mut args = Vec::new();

            if let Some(command) = &latex.command {
                args.push(format!("command = \"{command}\""));
            }

            if !args.is_empty() {
                attrs.push(format!("#[latex({})]", args.join(", ")))
            }
        }

        // Add #[markdown] attribute for main struct if necessary
        if let Some(markdown) = &schema.markdown
            && markdown.derive
        {
            let mut args = Vec::new();

            if let Some(template) = &markdown.template {
                args.push(format!("template = \"{template}\""));
            }
            if let Some(escape) = &markdown.escape {
                args.push(format!("escape = \"{escape}\""));
            }

            if !args.is_empty() {
                attrs.push(format!("#[markdown({})]", args.join(", ")))
            }
        }

        let attrs = attrs.join("\n");
        let options_attrs = options_attrs.join("\n");

        let mut fields = Vec::new();
        let mut used_types = HashSet::new();
        let mut options_types = HashSet::new();
        for (name, property) in schema.properties.iter() {
            let description = property
                .description
                .as_ref()
                .unwrap_or(name)
                .trim_end_matches('\n')
                .replace('\n', "\n    /// ")
                .to_string();

            let mut attrs = Vec::new();

            // Rewrite name as necessary for Rust compatibility
            let name = name.to_snake_case();

            // Determine Rust type for the property
            let (mut typ, is_vec) = if name == "type" {
                (format!(r#"MustBe!("{title}")"#), false)
            } else {
                let (typ, is_vec, ..) = Self::rust_type(dest, property)?;
                if property.is_core || property.is_required {
                    used_types.insert(typ.clone());
                } else {
                    options_types.insert(typ.clone());
                }
                (typ, is_vec)
            };

            // Does the field have a default?
            let mut default = property.default.as_ref().map(Self::rust_value);

            // Wrap type and defaults in generic types as necessary

            if is_vec {
                typ = format!("Vec<{typ}>");
            };

            if BOX_PROPERTIES.contains(&format!("{title}.{name}").as_str())
                || BOX_PROPERTIES.contains(&format!("*.{name}").as_str())
            {
                typ = format!("Box<{typ}>");
                default = default.map(|default| format!("Box::new({default})"));
            }

            if !property.is_required {
                typ = format!("Option<{typ}>");
                default = default.map(|default| format!("Some({default})"));
            }

            if let Some(default) = default {
                attrs.push(format!("#[default = {default}]"));
            }

            // Add #[serde] aliases for field
            if !property.aliases.is_empty() {
                let aliases = property
                    .aliases
                    .iter()
                    .map(|alias| format!("alias = \"{alias}\""))
                    .join(", ");
                attrs.push(format!("#[serde({aliases})]",));
            }

            // Add #[serde] attribute for field if necessary
            if property.editable == Some(true) {
                attrs.push("#[editable]".to_string());
                attrs.push(r#"#[serde(deserialize_with = "editable_string")]"#.to_string());
            } else if let Some(serde) = &property.serde {
                let mut args = Vec::new();

                if serde.default {
                    args.push("default".to_string());
                }

                if serde.flatten {
                    args.push("flatten".to_string());
                }

                if let Some(deserialize_with) = &serde.deserialize_with {
                    // This maintains consistency with previous implementation
                    // when `default` could nto be specified. But adding this here may
                    // not be necessary
                    if args.is_empty() {
                        args.push("default".to_string());
                    }

                    // `deserializeWith: none` is used in the schema to avoid the
                    // default behavior for arrays below (which is problematic for
                    // arrays of `Node` or `Primitive` (since they can be arrays themselves))
                    if deserialize_with != "none" {
                        args.push(format!("deserialize_with = \"{deserialize_with}\""));
                    }
                }

                if !args.is_empty() {
                    let args = args.join(", ");
                    attrs.push(format!("#[serde({args})]"))
                }
            } else if property.is_array() {
                if property.is_required {
                    attrs.push("#[serde(deserialize_with = \"one_or_many\")]".to_string())
                } else {
                    attrs.push(
                        "#[serde(default, deserialize_with = \"option_one_or_many\")]".to_string(),
                    )
                }
            }

            if !property.strip.is_empty() {
                let strip = property.strip.iter().join(", ");
                attrs.push(format!("#[strip({strip})]"));
            }

            // If walk is not specified, defaults to true for `content` property
            let walk = property.walk.unwrap_or_else(|| name == "content");
            if walk {
                attrs.push(String::from("#[walk]"));
            }

            // If patch is not specified, defaults to all formats for `content` property
            if derive_patch && (property.patch.is_some() || name == "content") {
                let formats = if let Some(patch) = &property.patch {
                    patch
                        .formats
                        .clone()
                        .unwrap_or_default()
                        .iter()
                        .map(|format| format!("format = \"{format}\""))
                        .join(", ")
                } else {
                    "format = \"all\"".to_string()
                };

                attrs.push(format!("#[patch({formats})]"));
            }

            // Add proptest related attributes
            if schema.proptest.is_some() {
                if let Some(proptest) = &property.proptest {
                    let mut modifiers = None;
                    for level in ProptestLevel::iter() {
                        if let Some(mods) = proptest.get(&level) {
                            modifiers = Some(mods);
                        };

                        let Some(mods) = modifiers else { continue };

                        let mut args = Vec::new();
                        if let Some(strategy) = &mods.strategy {
                            args.push(format!("strategy = r#\"{strategy}\"#"));
                        }
                        if let Some(value) = &mods.value {
                            args.push(format!("value = r#\"{value}\"#"));
                        }
                        if let Some(regex) = &mods.regex {
                            args.push(format!("regex = r#\"{regex}\"#"));
                        }
                        if let Some(filter) = &mods.filter {
                            args.push(format!("filter = r#\"{filter}\"#"));
                        }
                        if args.is_empty() {
                            continue;
                        }

                        attrs.push(format!(
                            r#"#[cfg_attr(feature = "proptest-{level}", proptest({args}))]"#,
                            args = args.join(",")
                        ));
                    }
                } else if !property.is_required {
                    // The default is for optional properties to be None at all proptest levels
                    attrs.push(String::from(
                        r#"#[cfg_attr(feature = "proptest", proptest(value = "None"))]"#,
                    ));
                } else {
                    // The default for all other properties is to generate their default at all proptest levels
                    attrs.push(String::from(
                        r#"#[cfg_attr(feature = "proptest", proptest(value = "Default::default()"))]"#
                    ));
                }
            }

            // Add #[dom] attribute for field if necessary
            if let (true, Some(dom)) = (
                schema.dom.as_ref().map(|dom| dom.derive).unwrap_or(true),
                &property.dom,
            ) {
                let mut args = Vec::new();

                if dom.skip {
                    args.push("skip".to_string());
                } else if let Some(with) = &dom.with {
                    args.push(format!("with = \"{with}\""));
                } else if let Some(elem) = &dom.elem {
                    args.push(format!("elem = \"{elem}\""));
                } else if let Some(attr) = &dom.attr {
                    args.push(format!("attr = \"{attr}\""));
                }

                attrs.push(format!("#[dom({})]", args.join(", ")))
            }

            // Add #[html] attribute for field if necessary
            if let Some(html) = &property.html
                && (derive_html || (!property.is_core && !property.is_required))
            {
                let mut args = Vec::new();

                if let Some(attr) = &html.attr {
                    args.push(format!("attr = \"{attr}\""));
                }
                if html.content {
                    args.push("content".to_string());
                }
                if let Some(slot) = &html.slot {
                    args.push(format!("slot = \"{slot}\""));
                }

                attrs.push(format!("#[html({})]", args.join(", ")))
            }

            // Add #[jats] attribute for field if necessary
            if schema.jats.as_ref().map(|jats| jats.derive).unwrap_or(true)
                && let Some(jats) = &property.jats
            {
                let mut args = Vec::new();

                if let Some(elem) = &jats.elem {
                    args.push(format!("elem = \"{elem}\""));
                }
                if !jats.attrs.is_empty() {
                    args.push(format!(
                        "attribs({})",
                        jats.attrs
                            .iter()
                            .map(|(name, value)| format!(
                                "{name} = \"{value}\"",
                                name = name.replace('-', "__").replace(':', "_")
                            ))
                            .join(", ")
                    ));
                }
                if let Some(attr) = &jats.attr {
                    args.push(format!("attr = \"{attr}\""));
                }
                if jats.content {
                    args.push("content".to_string());
                }

                attrs.push(format!("#[jats({})]", args.join(", ")))
            }

            let name = escape_keyword(&name);

            // Generate the code for the field
            let attrs = match attrs.is_empty() {
                true => String::new(),
                false => attrs.join("\n    ") + "\n    ",
            };
            let code = format!("/// {description}\n    {attrs}pub {name}: {typ},");

            fields.push((property.is_required, property.is_core, name, typ, code));
        }

        let optional_fields = fields
            .iter()
            .filter_map(|(is_required, is_core, .., field)| {
                (!is_required && !is_core).then_some(field)
            })
            .join("\n\n    ");

        let options = if optional_fields.is_empty() {
            String::new()
        } else if !has_jats_element(schema)
            && let Some(owner) = owners.get(&(options_attrs.clone(), optional_fields.clone()))
        {
            let module = escape_keyword(&owner.to_snake_case());
            format!(
                "\n\n/// Shares its fields and implementations with {owner}Options.\npub type {title}Options = super::{module}::{owner}Options;"
            )
        } else {
            used_types.extend(options_types);
            let definition = format!(
                r#"

{options_attrs}
pub struct {title}Options {{
    {optional_fields}
}}"#
            );
            owners
                .entry((options_attrs, optional_fields))
                .or_insert_with(|| title.clone());
            definition
        };

        let mut uses = used_types
            .iter()
            .filter(|used_type| *used_type != title)
            .sorted()
            .map(|used_type| {
                let module = used_type.to_snake_case();
                let module = escape_keyword(&module);
                format!("use super::{module}::{used_type};")
            })
            .join("\n");
        if !uses.is_empty() {
            uses.push_str("\n\n");
        }

        let mut core_fields = fields
            .iter()
            .filter_map(|(is_required, is_core, .., field)| {
                (*is_required || *is_core).then_some(field)
            })
            .join("\n\n    ");
        let html_flatten = if derive_html {
            "#[html(flatten)]\n    "
        } else {
            ""
        };
        let jats_flatten = if schema.jats.as_ref().map(|jats| jats.derive).unwrap_or(true) {
            "#[jats(flatten)]\n    "
        } else {
            Default::default()
        };
        if !options.is_empty() {
            core_fields += &format!(
                r#"

    /// Non-core optional fields
    #[serde(flatten)]
    {html_flatten}{jats_flatten}pub options: Box<{title}Options>,"#
            );
        }

        let required_fields = fields
            .iter()
            .filter_map(|(is_required, _is_core, name, typ, ..)| {
                (*is_required && name != "r#type").then_some((name, typ))
            })
            .collect_vec();

        let new = if required_fields.len() < 5 {
            let params = required_fields
                .iter()
                .map(|(name, typ)| format!("{name}: {typ}"))
                .join(", ");

            let args = required_fields
                .iter()
                .map(|(name, ..)| name.to_string())
                .join(",\n            ");

            let defaults = if required_fields.len() < fields.len() {
                format!(
                    "{comma_newline}..Default::default()",
                    comma_newline = if required_fields.is_empty() {
                        ""
                    } else {
                        ",\n            "
                    }
                )
            } else {
                String::new()
            };

            format!(
                r#"
    pub fn new({params}) -> Self {{
        Self {{
            {args}{defaults}
        }}
    }}"#
            )
        } else {
            String::new()
        };

        let uid_proptest = if schema.proptest.is_some() {
            r#"
    #[cfg_attr(feature = "proptest", proptest(value = "Default::default()"))]"#
        } else {
            ""
        };

        let nick: String = match &schema.nick {
            Some(nick) => nick.to_lowercase(),
            None => title.to_lowercase(),
        }
        .chars()
        .take(3)
        .collect();
        let nick = format!("const NICK: [u8; 3] = *b\"{nick}\";");

        let fn_node_type = format!(
            "pub fn node_type(&self) -> NodeType {{
        NodeType::{title}
    }}"
        );

        Ok(Some((
            path,
            format!(
                r#"{GENERATED_COMMENT}

use crate::prelude::*;

{uses}/// {description}
{attrs}
pub struct {title} {{
    {core_fields}

    /// A unique identifier for a node within a document
    #[serde(skip)]{uid_proptest}
    pub uid: NodeUid
}}{options}

impl {title} {{
    {nick}
    
    {fn_node_type}

    pub fn node_id(&self) -> NodeId {{
        NodeId::new(&Self::NICK, &self.uid)
    }}
    {new}
}}
"#
            ),
        )))
    }

    /// Generate a Rust `enum` for an `anyOf` root schema or property schema.
    ///
    /// Returns the name of the generated enum.
    fn rust_any_of(dest: &Path, schema: &Schema) -> Result<String> {
        let Some(any_of) = &schema.any_of else {
            bail!("Schema has no anyOf");
        };

        let variants = any_of
            .iter()
            .map(|schema| {
                let (typ, is_array, is_type) = Self::rust_type(dest, schema)?;
                let variant = if is_array {
                    Self::rust_array_of(dest, &typ)?
                } else {
                    typ
                };
                Ok::<_, Report>((variant, is_type, schema.clone()))
            })
            .collect::<Result<Vec<_>>>()?;

        let name = schema
            .title
            .clone()
            .unwrap_or_else(|| variants.iter().map(|(variant, ..)| variant).join("Or"));

        let path = dest.join(format!("{}.rs", name.to_snake_case()));
        if path.exists() {
            return Ok(name);
        }

        let description = if let Some(title) = &schema.title {
            schema
                .description
                .as_ref()
                .unwrap_or(title)
                .trim_end_matches('\n')
                .replace('\n', "\n    /// ")
                .to_string()
        } else {
            variants
                .iter()
                .map(|(variant, ..)| format!("[`{variant}`]"))
                .join(" or ")
        };

        let mut uses = variants
            .iter()
            .sorted_by(|(a, ..), (b, ..)| a.cmp(b))
            .filter_map(|(variant, is_type, ..)| {
                let module = variant.to_snake_case();
                let module = escape_keyword(&module);
                is_type.then_some(format!("use super::{module}::{variant};",))
            })
            .join("\n");
        if !uses.is_empty() {
            uses.push_str("\n\n");
        }

        let default = schema
            .default
            .as_ref()
            .map(Self::rust_value)
            .or(variants.first().map(|(variant, ..)| variant.clone()));

        let mut unit_variants = true;
        let variant_metadata = variants
            .iter()
            .filter_map(|(variant, is_type, schema)| {
                if *is_type {
                    return None;
                }
                let jid = schema.jid.as_deref()?;
                if !jid.starts_with("credit:") {
                    return None;
                }
                let canonical_name = schema
                    .aliases
                    .first()
                    .map_or(variant.as_str(), String::as_str);
                Some(format!(r#"(Self::{variant}, "{jid}", "{canonical_name}")"#))
            })
            .join(",\n        ");

        let variant_metadata = if variant_metadata.is_empty() {
            String::new()
        } else {
            format!(
                r#"

impl {name} {{
    /// Metadata for variants in the CRediT vocabulary.
    pub(crate) const CREDIT_METADATA: &'static [(Self, &'static str, &'static str)] = &[
        {variant_metadata}
    ];
}}"#
            )
        };

        // The three large unions dispatch entities by their type discriminator.
        // Their primitive variants and object fallback are handled in dispatch.rs.
        let dispatch = if matches!(name.as_str(), "Node" | "Block" | "Inline") {
            let arms = variants
                .iter()
                .filter(|(variant, ..)| !NO_GENERATE_MODULE.contains(&variant.as_str()))
                .map(|(variant, ..)| {
                    format!(
                        r#""{variant}" => crate::dispatch::selected(input).map(Self::{variant}),"#
                    )
                })
                .join("\n            ");
            format!(
                r#"

impl crate::dispatch::EntityUnion for {name} {{
    fn deserialize_entity<'de, D: serde::Deserializer<'de>>(tag: &str, input: D) -> Result<Self, D::Error> {{
        match tag {{
            {arms}
            _ => Err(serde::de::Error::custom(format_args!("unknown {name} type {{tag}}"))),
        }}
    }}
}}"#
            )
        } else {
            String::new()
        };

        let variants = variants
            .into_iter()
            .map(|(variant, is_type, variant_schema)| {
                let mut attrs = Vec::new();

                // Add default attribute if the variant is the default
                if let Some(default) = &default
                    && default == &variant
                {
                    attrs.push(String::from("#[default]"))
                }

                // Add serde rename if the variant has any
                if let Some(rename) = variant_schema
                    .serde
                    .as_ref()
                    .and_then(|serde| serde.rename.as_ref())
                {
                    attrs.push(format!(r#"#[serde(rename = "{rename}")]"#,));
                }

                // Add serde aliases if the variant has any
                if !variant_schema.aliases.is_empty() {
                    let aliases = variant_schema
                        .aliases
                        .iter()
                        .map(|alias| format!(r#"alias = "{alias}""#))
                        .join(", ");
                    attrs.push(format!("#[serde({aliases})]",));
                }

                // Add proptest related attributes
                if let Some(proptest) = &variant_schema.proptest {
                    let mut modifiers = None;
                    for level in ProptestLevel::iter() {
                        if let Some(mods) = proptest.get(&level) {
                            modifiers = Some(mods);
                        };

                        let Some(mods) = modifiers else { continue };

                        let mut args = Vec::new();
                        if mods.skip {
                            args.push(String::from("skip"))
                        }
                        if let Some(weight) = mods.weight {
                            args.push(format!("weight = {weight}"))
                        }
                        if let Some(strategy) = &mods.strategy {
                            args.push(format!("strategy = r#\"{strategy}\"#"));
                        }
                        if let Some(value) = &mods.value {
                            args.push(format!("value = r#\"{value}\"#"));
                        }
                        if let Some(regex) = &mods.regex {
                            args.push(format!("regex = r#\"{regex}\"#"));
                        }
                        if let Some(filter) = &mods.filter {
                            args.push(format!("filter = r#\"{filter}\"#"));
                        }
                        if args.is_empty() {
                            continue;
                        }

                        attrs.push(format!(
                            r#"#[cfg_attr(feature = "proptest-{level}", proptest({args}))]"#,
                            args = args.join(",")
                        ));
                    }
                }

                let mut attrs = attrs.join("\n    ");
                if !attrs.is_empty() {
                    attrs.push_str("\n    ");
                }

                let desc = variant_schema
                    .description
                    .as_ref()
                    .map(|desc| format!("/// {}\n    ", desc.replace('\n', " ")))
                    .unwrap_or_default();

                if is_type {
                    unit_variants = false;
                    format!("{desc}{attrs}{variant}({variant}),")
                } else {
                    format!("{desc}{attrs}{variant},")
                }
            })
            .join("\n\n    ");

        let mut attrs = vec![];

        let mut derives = vec![
            "Debug",
            "strum::Display",
            "Clone",
            "PartialEq",
            "Serialize",
            "Deserialize",
            "InspectNode",
            "ProbeNode",
            "StripNode",
            "WalkNode",
            "WriteNode",
        ];

        if !dispatch.is_empty() {
            derives.retain(|name| *name != "Deserialize");
        }

        if default.is_some() {
            derives.push("SmartDefault");
        };

        if unit_variants {
            derives.push("Copy");
            derives.push("EnumString");
        };

        let title = name.as_str();

        if unit_variants && !NO_ORD.contains(&title) {
            derives.push("Eq, PartialOrd, Ord");
        }

        if unit_variants {
            derives.push("Hash");
        }

        if !NO_READ_NODE.contains(&title) {
            derives.push("ReadNode");
        }

        if schema
            .patch
            .as_ref()
            .map(|spec| spec.derive)
            .unwrap_or(true)
        {
            derives.push("PatchNode");
        }

        // Codec derives
        {
            if schema.dom.as_ref().map(|spec| spec.derive).unwrap_or(true) {
                derives.push("DomCodec");
            }

            if schema.html.as_ref().is_none_or(|html| html.derive) {
                derives.push("HtmlCodec");
            }

            if schema.jats.as_ref().map(|spec| spec.derive).unwrap_or(true) {
                derives.push("JatsCodec");
            }

            if schema
                .latex
                .as_ref()
                .map(|spec| spec.derive)
                .unwrap_or(true)
            {
                derives.push("LatexCodec");
            }

            if schema
                .markdown
                .as_ref()
                .map(|spec| spec.derive)
                .unwrap_or(true)
            {
                derives.push("MarkdownCodec");
            }

            derives.push("TextCodec");
        }

        attrs.push(format!("#[derive({})]", derives.join(", ")));

        if !unit_variants {
            attrs.push("#[serde(untagged)]".into());
        }

        if unit_variants {
            attrs.push(String::from("#[strum(ascii_case_insensitive)]"));
        };

        // Add proptest related attributes
        if let Some(proptest) = &schema.proptest {
            attrs.push(String::from(
                r#"#[cfg_attr(feature = "proptest", derive(Arbitrary))]"#,
            ));

            let mut modifiers = None;
            for level in ProptestLevel::iter() {
                if let Some(mods) = proptest.get(&level) {
                    modifiers = Some(mods);
                };

                let Some(mods) = modifiers else { continue };

                let mut args = Vec::new();
                if let Some(filter) = &mods.filter {
                    args.push(format!("filter = r#\"{filter}\"#"));
                }
                if args.is_empty() {
                    continue;
                }

                attrs.push(format!(
                    r#"#[cfg_attr(feature = "proptest-{level}", proptest({args}))]"#,
                    args = args.join(",")
                ));
            }
        }

        let attrs = attrs.join("\n");

        let rust = format!(
            r#"{GENERATED_COMMENT}

use crate::prelude::*;

{uses}/// {description}
{attrs}
pub enum {name} {{
    {variants}
}}{variant_metadata}{dispatch}
"#
        );
        std::fs::write(path, rust)?;

        Ok(name)
    }

    /// Generate a Rust `type` for an array of a type
    ///
    /// Returns the name of the generated type which will be the plural
    /// of the type of the array items.
    fn rust_array_of(dest: &Path, item_type: &str) -> Result<String> {
        let name = item_type.to_plural();

        let path = dest.join(format!("{}.rs", name.to_snake_case()));
        if path.exists() {
            return Ok(name);
        }

        let module = item_type.to_snake_case();
        let rust = format!(
            r#"{GENERATED_COMMENT}

use super::{module}::{item_type};

pub type {name} = Vec<{item_type}>;
"#
        );
        std::fs::write(path, rust)?;

        Ok(name)
    }

    /// Generate a Rust representation of a JSON schema value
    ///
    /// Returns a literal to the type of value.
    fn rust_value(value: &Value) -> String {
        match value {
            Value::Null => "Null".to_string(),
            Value::Boolean(inner) => inner.to_string(),
            Value::Integer(inner) => inner.to_string(),
            Value::Number(inner) => inner.to_string(),
            Value::String(inner) => inner.to_string(),
            _ => "Unhandled value type".to_string(),
        }
    }
}
