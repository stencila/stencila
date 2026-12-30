//! The meta-schema for schemas in the Stencila Schema

use std::{collections::BTreeMap, fmt::Display, path::PathBuf};

use eyre::{Context, Report, Result, bail, eyre};
use indexmap::IndexMap;
use inflector::Inflector;
use itertools::Itertools;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize, Serializer};
use serde_json::json;
use serde_with::skip_serializing_none;
use serde_yaml;
use smart_default::SmartDefault;
use strum::{Display, EnumIter};
use tokio::fs::read_to_string;

/// A schema in the Stencila Schema
///
/// This meta-schema is based on JSON Schema with custom extensions
/// to meet the needs of Stencila Schema.
///
/// Only the JSON Schema properties actually used by Stencila Schema,
/// are included in the meta-schema. An error will be thrown if a schema
/// as an unknown property.
///
/// Much of the documentation provided here for JSON Schema properties is
/// drawn directly from
/// https://json-schema.org/draft/2020-12/json-schema-core.html and
/// https://json-schema.org/draft/2020-12/json-schema-validation.html.
///
/// The current version of this meta-schema is published a https://stencila.org/meta.schema.json.
/// Previous versions are available via https://stencila.org/<version>/meta.schema.json
/// (replace `<version>` with the version tag name e.g. `v2.0.0-alpha.6`).
///
/// Stencila Schema authors should start the schema with the `$schema` keyword pointing
/// to this meta-schema. Amongst other things, this provides useful tool tips and input validation
/// in several commonly used code editors.
#[skip_serializing_none]
#[derive(Debug, SmartDefault, Clone, Deserialize, Serialize, JsonSchema)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Schema {
    /// The meta-schema of the schema
    ///
    /// The value of this keyword MUST be "https://stencila.org/meta.schema.json".
    #[serde(rename = "$schema")]
    pub schema: Option<String>,

    /// The JSON Schema id for the schema
    ///
    /// The value of this keyword MUST be a URI. It is automatically
    /// generated for each schema.Stencila Schema authors should use
    /// the `@id` property instead.
    #[serde(rename = "$id")]
    pub id: Option<String>,

    /// The JSON-LD id for the schema
    ///
    /// The value of this keyword MUST be a string.
    /// If the schema belongs to another vocabulary such as schema.org, prefix the
    /// id which that. e.g. `schema:Person`, otherwise, prefix it with `stencila`.
    #[serde(rename = "@id")]
    pub jid: Option<String>,

    /// A description of the schema
    ///
    /// The value of this keyword MUST be a string.
    pub title: Option<String>,

    /// The short identifier for this type
    ///
    /// Used to prefix `NodeId`s to add type information to them.
    /// Defaults to the lowercase first three letters of the `title`.
    pub nick: Option<String>,

    /// The title of the schema that this schema extends
    #[serde(
        deserialize_with = "deserialize_string_or_array",
        skip_serializing_if = "Vec::is_empty"
    )]
    #[schemars(schema_with = "schema_string_or_array")]
    pub extends: Vec<String>,

    /// The category of the schema
    #[serde(skip_serializing_if = "Category::is_default")]
    pub category: Category,

    /// Whether the schema is only an abstract base for other schemas
    ///
    /// Types are usually not generated for abstract schemas.
    #[serde(skip_serializing_if = "is_false")]
    pub r#abstract: bool,

    /// A description of the schema
    ///
    /// The value of this keyword MUST be a string.
    /// The description SHOULD be short, use `$comment` for more extensive
    /// descriptive content.
    pub description: Option<String>,

    /// Comments for the schema
    ///
    /// The value of this keyword MUST be a string.
    /// Use this for more extensive descriptive content such as the
    /// decisions made in the design of the schema.
    #[serde(rename = "$comment")]
    pub comment: Option<String>,

    /// Analogues in external schemas and document models
    ///
    /// Use this field to list closely related types, elements, or nodes from
    /// other vocabularies and formats such as schema.org, HTML, JATS, MDAST,
    /// MyST, and Pandoc.
    ///
    /// For common registries, prefer compact identifiers in the `id` field such
    /// as `schema:Person`, `html:p`, `jats:p`, or `pandoc:Para`. These are
    /// resolved into human-readable labels and documentation links when schema
    /// reference docs are generated.
    ///
    /// For arbitrary external analogues, provide an explicit `name` and `url`.
    /// Use `notes` to summarize key similarities and differences.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub analogues: Vec<Analogue>,

    /// The status of the schema
    #[serde(skip_serializing_if = "Status::is_default")]
    pub status: Status,

    /// Aliases which may be used for a property name
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,

    /// The stripping scopes that the property should be stripped for
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub strip: Vec<StripScopes>,

    /// Options for patching the type or property
    pub patch: Option<PatchOptions>,

    /// Whether a property should be visited when the node is walked over
    pub walk: Option<bool>,

    /// Whether this string supports collaborative editing and character patches
    pub editable: Option<bool>,

    /// Options for serializing the type or property using Serde
    pub serde: Option<SerdeOptions>,

    /// Options for encoding the type or property to HTML for the browser DOM
    pub dom: Option<DomOptions>,

    /// Options for encoding the type or property to/from HTML
    pub html: Option<HtmlOptions>,

    /// Options for encoding the type or property to/from JATS XML
    pub jats: Option<JatsOptions>,

    /// Options for encoding the type or property to LaTeX
    pub latex: Option<LatexOptions>,

    /// Options for encoding the type or property to Markdown
    pub markdown: Option<MarkdownOptions>,

    /// Options for encoding the type or property to plain text
    pub text: Option<TextOptions>,

    /// Options for property testing
    pub proptest: Option<BTreeMap<ProptestLevel, ProptestOptions>>,

    /// A reference to another schema in Stencila Schema
    ///
    /// The value of this keyword MUST be a string of the
    /// title of the schema being referenced.
    #[serde(rename = "$ref", serialize_with = "serialize_ref_option")]
    pub r#ref: Option<String>,

    // Validation keywords for any instance type
    /// The value of this keyword MUST be either a string or an array.  If it
    /// is an array, elements of the array MUST be strings and MUST be
    /// unique.
    ///
    /// String values MUST be one of the six primitive types ("null",
    /// "boolean", "object", "array", "number", or "string"), or "integer"
    /// which matches any number with a zero fractional part.
    ///
    /// An instance validates if and only if the instance is in any of the
    /// sets listed for this keyword.
    pub r#type: Option<Type>,

    /// The value of this keyword MUST be an array.  This array SHOULD have
    /// at least one element.  Elements in the array SHOULD be unique.
    ///
    /// An instance validates successfully against this keyword if its value
    /// is equal to one of the elements in this keyword's array value.
    ///
    /// Elements in the array might be of any type, including null.
    pub r#enum: Option<Vec<Value>>,

    /// The value of this keyword MAY be of any type, including null.
    ///
    /// Use of this keyword is functionally equivalent to an "enum"
    /// with a single value.
    ///
    /// An instance validates successfully against this keyword if its value
    /// is equal to the value of the keyword.
    pub r#const: Option<Value>,

    // Validation keywords for numeric instances (number and integer)
    /// The exclusive minimum valid value
    ///
    /// The value of "exclusiveMinimum" MUST be a number, representing an exclusive lower limit for a numeric instance.
    /// If the instance is a number, then the instance is valid only if it has a value strictly greater than
    /// (not equal to) "exclusiveMinimum".
    pub exclusive_minimum: Option<f64>,

    /// The minimum valid value
    ///
    /// The value of "minimum" MUST be a number, representing an inclusive lower limit for a numeric instance.
    /// If the instance is a number, then this keyword validates only if the instance is greater than or exactly
    /// equal to "minimum".
    pub minimum: Option<f64>,

    /// The exclusive maximum valid value
    ///
    /// The value of "exclusiveMaximum" MUST be a number, representing an exclusive upper limit for a numeric instance.
    /// If the instance is a number, then the instance is valid only if it has a value strictly less than
    /// (not equal to) "exclusiveMaximum".
    pub exclusive_maximum: Option<f64>,

    /// The maximum valid value
    ///
    /// The value of "maximum" MUST be a number, representing an inclusive upper limit for a numeric instance.
    /// If the instance is a number, then this keyword validates only if the instance is less than or exactly
    /// equal to "maximum".
    pub maximum: Option<f64>,

    // Validation keywords for strings
    /// The expected format of the value
    ///
    /// The value of this keyword MUST be a string. This string SHOULD be a valid regular expression,
    /// according to the ECMA-262 regular expression dialect. A string instance is considered valid
    /// if the regular expression matches the instance successfully. Recall: regular expressions
    /// are not implicitly anchored.
    pub pattern: Option<String>,

    /// The expected format of the value
    pub format: Option<String>,

    // Validation keywords for arrays
    /// Subschema for valid items in the array
    ///
    /// The value of "items" MUST be a valid JSON Schema. This keyword applies its
    /// subschema to all instance array elements.
    pub items: Option<Items>,

    /// The minimum number of items in the array
    ///
    /// The value of this keyword MUST be a non-negative integer. An array instance
    /// is valid against "minItems" if its size is greater than, or equal to, the
    /// value of this keyword. Omitting this keyword has the same behavior as a
    /// value of 0.
    pub min_items: Option<usize>,

    /// The maximum number of items in the array
    ///
    /// The value of this keyword MUST be a non-negative integer. An array instance
    /// is valid against "maxItems" if its size is less than, or equal to, the value
    /// of this keyword.
    pub max_items: Option<usize>,

    // Validation keywords for objects
    /// The names of required properties of an object schema
    ///
    /// The value of this keyword MUST be an array. Elements of this array, if any, MUST be strings,
    /// and MUST be unique. An object instance is valid against this keyword if every item in the array
    /// is the name of a property in the instance. Omitting this keyword has the same behavior
    /// as an empty array.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub required: Vec<String>,

    /// Core properties, which although optional, should not be placed in
    /// the `options` field of generated Rust types
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub core: Vec<String>,

    /// The properties of an object schema
    ///
    /// The value of "properties" MUST be an object. Each value of this object MUST be a valid JSON Schema.
    /// Validation succeeds if, for each name that appears in both the instance and as a name within this
    /// keyword's value, the child instance for that name successfully validates against the corresponding
    /// schema. The annotation result of this keyword is the set of instance property names matched by this keyword.
    ///
    /// Omitting this keyword has the same assertion behavior as an empty object.
    #[serde(skip_serializing_if = "IndexMap::is_empty")]
    pub properties: IndexMap<String, Schema>,

    /// The subschema for additional properties
    ///
    /// The value of "additionalProperties" MUST be a valid JSON Schema. The behavior of this keyword
    /// depends on the presence and annotation results of "properties" and "patternProperties" within
    /// the same schema object. Validation with "additionalProperties" applies only to the child
    /// values of instance names that do not appear in the annotation results of either "properties"
    /// or "patternProperties". For all such properties, validation succeeds if the child instance
    /// validates against the "additionalProperties" schema.
    pub additional_properties: Option<Box<Schema>>,

    // Validation keywords for unions
    /// Subschema of a union type
    ///
    /// This keyword's value MUST be a non-empty array. Each item of the array MUST be a valid JSON Schema.
    /// An instance validates successfully against this keyword if it validates successfully against at least
    /// one schema defined by this keyword's value. Note that when annotations are being collected, all
    /// subschemas MUST be examined so that annotations are collected from each subschema that validates
    /// successfully.
    pub any_of: Option<Vec<Schema>>,

    /// A default value for the schema
    ///
    /// There are no restrictions placed on the value of this keyword. When multiple occurrences
    /// of this keyword are applicable to a single sub-instance, implementations SHOULD remove
    /// duplicates. This keyword can be used to supply a default JSON value associated with a
    /// particular schema. It is RECOMMENDED that a default value be valid against the associated schema.
    pub default: Option<Value>,

    // Derived properties, not intended to be specified in schema, but
    // used internally when generating code etc.
    /// The schema that the property is defined on
    #[serde(skip)]
    pub defined_on: String,

    /// Whether this is a property schema and is inherited from another
    /// schema that the _parent_ schema extends.
    #[serde(skip)]
    pub is_inherited: bool,

    /// Whether this is a property schema and overrides the same property in another
    /// schema that the _parent_ schema extends.
    #[serde(skip)]
    pub is_override: bool,

    /// Whether this is a property schema and is required (is in the `required` keyword
    /// of the _parent_ schema).
    #[serde(skip)]
    pub is_required: bool,

    /// Whether this is a property schema and is core (is in the `core` keyword
    /// of the _parent_ schema).
    #[serde(skip)]
    pub is_core: bool,

    /// Whether the `extend()` method has been run on this schema yet
    #[serde(skip)]
    pub is_extended: bool,
}

/// An analogue in an external schema, specification, or document model
#[skip_serializing_none]
#[derive(Debug, Clone, SmartDefault, Deserialize, Serialize, JsonSchema)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Analogue {
    /// A compact identifier for a known registry entry
    ///
    /// Examples include `schema:Person`, `html:p`, `jats:p`, and `pandoc:Para`.
    /// The prefix identifies the external registry and the suffix identifies the
    /// specific type, element, or node within it.
    pub id: Option<String>,

    /// A human-readable label for an arbitrary external analogue
    ///
    /// Use together with `url` when the analogue is not represented using a
    /// compact `id` in a known registry.
    pub name: Option<String>,

    /// A documentation URL for an arbitrary external analogue
    ///
    /// Use together with `name` when the analogue is not represented using a
    /// compact `id` in a known registry.
    pub url: Option<String>,

    /// Notes on key similarities and differences
    pub notes: Option<String>,
}

#[derive(Debug, Display, Default, Clone, Copy, Deserialize, Serialize, JsonSchema)]
#[strum(serialize_all = "kebab-case")]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    Planned,
    Experimental,
    UnderDevelopment,
    Alpha,
    Beta,
    #[default]
    Stable,
}

impl Status {
    /// Whether the status is the default
    pub fn is_default(&self) -> bool {
        matches!(self, Self::Stable)
    }

    /// Get the emoji associated with the status
    pub fn emoji(&self) -> &str {
        use Status::*;
        match self {
            Planned => "🧭",
            Experimental => "🧪",
            UnderDevelopment => "🚧",
            Alpha => "⚠️",
            Beta => "🔶",
            Stable => "🟢",
        }
    }
}

#[derive(
    Debug,
    Default,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    Deserialize,
    Serialize,
    Display,
    JsonSchema,
    EnumIter,
)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum Category {
    /// Node types that are creative works or related to them
    Works,
    /// Node types related to prose
    Prose,
    /// Node types related to displaying math symbols and equations
    Math,
    /// Node types related to code in a programming language
    Code,
    /// Node types related to data and its validation
    Data,
    /// Node types related to control flow and execution of documents
    Flow,
    /// Node types related to visual styling
    Style,
    /// Node types related to editing documents
    Edits,
    /// All other node types
    #[default]
    Other,
}

impl Category {
    fn is_default(&self) -> bool {
        matches!(self, Self::Other)
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, Display, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Type {
    String,
    Number,
    Integer,
    Boolean,
    Object,
    Array,
    Null,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum Value {
    String(String),
    Number(f64),
    Integer(i64),
    Boolean(bool),
    Object(IndexMap<String, Value>),
    Array(Vec<Value>),
    #[serde(rename = "null")]
    Null,
}

impl Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use Value::*;
        match self {
            String(value) => write!(f, "{value}"),
            Number(value) => write!(f, "{value}"),
            Integer(value) => write!(f, "{value}"),
            Boolean(value) => write!(f, "{value}"),
            Object(value) => write!(
                f,
                "{}",
                value.values().map(|item| item.to_string()).join(", ")
            ),
            Array(value) => write!(
                f,
                "{}",
                value.iter().map(|item| item.to_string()).join(", ")
            ),
            Null => write!(f, "null"),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum Items {
    // This should be `Option<Box<Schema>>` but serde have difficulty resolving
    // the non-list variants given that the properties are optional
    Ref(ItemsRef),
    Type(ItemsType),
    AnyOf(ItemsAnyOf),
    List(Vec<Schema>),
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct ItemsRef {
    #[serde(rename = "$ref", serialize_with = "serialize_ref")]
    pub r#ref: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct ItemsType {
    pub r#type: Type,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct ItemsAnyOf {
    #[serde(rename = "anyOf", skip_serializing_if = "Vec::is_empty")]
    pub r#any_of: Vec<Schema>,
}

/// Targets for stripping properties
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema, Display)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum StripScopes {
    Authors,
    Metadata,
    Content,
    Archive,
    Temporary,
    Code,
    Compilation,
    Execution,
    Output,
    Timestamps,
}

/// Options for property testing
#[skip_serializing_none]
#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ProptestOptions {
    /// A description of the options
    pub description: Option<String>,

    /// Whether to skip the member of a union type, or variant of an enumeration.
    ///
    /// See https://proptest-rs.github.io/proptest/proptest-derive/modifiers.html#skip
    #[serde(skip_serializing_if = "is_false")]
    pub skip: bool,

    /// The relative weight given to the member of a union type, or variant of an enumeration.
    ///
    /// See https://proptest-rs.github.io/proptest/proptest-derive/modifiers.html#weight
    pub weight: Option<u32>,

    /// A Rust expression for generating a value
    ///
    /// Should only be used on members of union types, variants of enumerations, or properties
    /// of object types.
    /// See https://proptest-rs.github.io/proptest/proptest-derive/modifiers.html#strategy
    pub strategy: Option<String>,

    /// A Rust expression for generating a constant value for the property
    ///
    /// Usually only used on properties of object types.
    /// See https://proptest-rs.github.io/proptest/proptest-derive/modifiers.html#value
    pub value: Option<String>,

    /// A regular expression to randomly generate characters for the property
    ///
    /// Should only be used on properties of object types.
    /// See https://proptest-rs.github.io/proptest/proptest-derive/modifiers.html#regex
    pub regex: Option<String>,

    /// A Rust expression or function name for filtering objects and/or their properties
    ///
    /// Can be used on object types, union types, enumerations and properties.
    /// Avoid using if possible.
    /// See https://proptest-rs.github.io/proptest/proptest-derive/modifiers.html#filter
    pub filter: Option<String>,
}

/// The property testing randomness level
#[derive(
    Debug,
    Clone,
    Deserialize,
    Serialize,
    JsonSchema,
    Display,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    EnumIter,
)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum ProptestLevel {
    Min,
    Low,
    High,
    Max,
}

/// Options used when merging nodes
#[skip_serializing_none]
#[derive(Debug, Clone, SmartDefault, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct PatchOptions {
    /// Whether the `PatchNode` trait should be derived for the type
    #[serde(skip_serializing_if = "is_true")]
    #[default = true]
    pub derive: bool,

    /// A custom function for applying patch operations
    ///
    /// This function has a similar signature to `PatchNode::apply` but returns
    /// `Result<bool>`. If the function does not handle the operation it
    /// should return `Ok(false)`, in which case the derived implementation
    /// may attempt to handle it.
    #[serde(rename = "applyWith")]
    pub apply_with: Option<String>,

    /// Whether the `authors` of the context should be "taken" (i.e made not
    /// available to child nodes).
    #[serde(rename = "takeAuthors", skip_serializing_if = "is_false")]
    #[default = false]
    pub take_authors: bool,

    /// The formats from which the property should be patched for
    ///
    /// Only formats that support the property should be included.
    /// If this list is present (i.e. not `None`) but empty, it is
    /// assumed that the property is supported by all formats.
    pub formats: Option<Vec<String>>,
}

/// Options for `serde` serialization/deserialization
#[skip_serializing_none]
#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct SerdeOptions {
    /// Set the `default` attribute of a field
    ///
    /// See https://serde.rs/field-attrs.html#default
    #[serde(skip_serializing_if = "is_false")]
    pub default: bool,

    /// Set the `flatten` attribute of a field
    ///
    /// See https://serde.rs/field-attrs.html#flatten
    #[serde(skip_serializing_if = "is_false")]
    pub flatten: bool,

    /// Set the `rename` attribute to an enum variant
    ///
    /// See https://serde.rs/field-attrs.html#rename
    pub rename: Option<String>,

    /// Add an `alias` attribute to an enum variant
    ///
    /// See https://serde.rs/field-attrs.html#alias
    pub alias: Option<String>,

    /// Set the `deserialize_with` attribute of a field
    ///
    /// See https://serde.rs/field-attrs.html#deserialize_with
    pub deserialize_with: Option<String>,
}

/// Options for deriving the `DomCodec` trait
#[skip_serializing_none]
#[derive(Debug, Clone, SmartDefault, Deserialize, Serialize, JsonSchema)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct DomOptions {
    /// Whether the `DomCodec` trait should be derived for the type
    #[serde(skip_serializing_if = "is_true")]
    #[default = true]
    pub derive: bool,

    /// Whether to skip encoding a property to DOM HTML
    #[serde(skip_serializing_if = "is_false")]
    #[default = false]
    pub skip: bool,

    /// The HTML element name to wrap the children or for a specific property
    ///
    /// If supplied for a struct, the elem will be used to wrap the children
    /// of the node.
    ///
    /// If not supplied for a property it will be encoded as an attribute
    /// on the parent element.
    pub elem: Option<String>,

    /// The HTML attribute name for a property
    ///
    /// Should only be used if `elem` is `None`. If not supplied, defaults
    /// to the name of the attribute converted to kebab-case.
    pub attr: Option<String>,

    /// The name of a function to use to encode a property to an attribute
    ///
    /// If specified, `elem` and `attr` will be ignored.
    pub with: Option<String>,
}

/// Options for conversion to/from HTML
#[skip_serializing_none]
#[derive(Debug, Clone, SmartDefault, Deserialize, Serialize, JsonSchema)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct HtmlOptions {
    /// The name of the HTML element to use for a type or property
    pub elem: Option<String>,

    /// Attributes which should be added to the HTML element
    #[serde(skip_serializing_if = "IndexMap::is_empty")]
    pub attrs: IndexMap<String, String>,

    /// Whether the HtmlCodec trait should be derived for the type
    #[serde(skip_serializing_if = "is_true")]
    #[default = true]
    pub derive: bool,

    /// The HTML attribute name for a property
    ///
    /// Should only be used when `elem` is not `None`. When `elem` is `None`,
    /// the name of the attribute will be the name of the property.
    pub attr: Option<String>,

    /// Whether a property should be encoded as content of the parent element
    #[serde(skip_serializing_if = "is_false")]
    pub content: bool,

    /// Whether a property should be encoded as a slot of the parent element
    /// and the HTML element (e.g. `div`) to use for that slot
    pub slot: Option<String>,
}

/// Options for conversion to/from JATS XML
#[skip_serializing_none]
#[derive(Debug, Clone, SmartDefault, Deserialize, Serialize, JsonSchema)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct JatsOptions {
    /// Whether the `JatsCodec` trait should be derived for the type
    #[serde(skip_serializing_if = "is_true")]
    #[default = true]
    pub derive: bool,

    /// The name of the JATS element to use for a type or property
    pub elem: Option<String>,

    /// Attributes which should be added to the JATS element
    #[serde(skip_serializing_if = "IndexMap::is_empty")]
    pub attrs: IndexMap<String, String>,

    /// The name of the JATS attribute to use for a property
    ///
    /// Should only be used when `elem` is not `None`. When `elem` is `None`,
    /// the name of the attribute will be the name of the property.
    pub attr: Option<String>,

    /// Whether a property should be encoded as content of the parent element
    #[serde(skip_serializing_if = "is_false")]
    pub content: bool,
}

#[cfg(test)]
mod codec_options_tests {
    use super::{HtmlOptions, JatsOptions};

    #[test]
    fn html_derive_defaults_true_and_can_be_disabled() -> Result<(), serde_yaml::Error> {
        let default: HtmlOptions = serde_yaml::from_str("{}")?;
        assert!(default.derive);
        let manual: HtmlOptions = serde_yaml::from_str("derive: false")?;
        assert!(!manual.derive);
        assert!(serde_yaml::from_str::<HtmlOptions>("special: true").is_err());
        Ok(())
    }

    #[test]
    fn jats_derive_defaults_true_and_can_be_disabled() -> Result<(), serde_yaml::Error> {
        let default: JatsOptions = serde_yaml::from_str("{}")?;
        assert!(default.derive);

        let manual: JatsOptions = serde_yaml::from_str("derive: false")?;
        assert!(!manual.derive);
        Ok(())
    }

    #[test]
    fn jats_special_is_no_longer_supported() {
        let result = serde_yaml::from_str::<JatsOptions>("special: true");
        assert!(result.is_err());
    }
}

/// Options for deriving the `LatexCodec` trait
#[skip_serializing_none]
#[derive(Debug, Clone, SmartDefault, Deserialize, Serialize, JsonSchema)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct LatexOptions {
    /// Whether the `LatexCodec` trait should be derived for the type
    #[serde(skip_serializing_if = "is_true")]
    #[default = true]
    pub derive: bool,

    /// The name of the command to wrap the node in
    pub command: Option<String>,
}

/// Options for deriving the `MarkdownCodec` trait
#[skip_serializing_none]
#[derive(Debug, Clone, SmartDefault, Deserialize, Serialize, JsonSchema)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct MarkdownOptions {
    /// Whether the `MarkdownCodec` trait should be derived for the type
    #[serde(skip_serializing_if = "is_true")]
    #[default = true]
    pub derive: bool,

    /// The template to use to encode to Markdown
    pub template: Option<String>,

    /// Character to escape when using the template to encode to Markdown
    pub escape: Option<String>,
}

/// Options for deriving the `TextCodec` trait
#[skip_serializing_none]
#[derive(Debug, Clone, SmartDefault, Deserialize, Serialize, JsonSchema)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct TextOptions {
    /// Whether the `TextCodec` trait should be derived for the type
    #[serde(skip_serializing_if = "is_true")]
    #[default = true]
    pub derive: bool,
}

impl Schema {
    /// Read a `schema/*.yaml` file into a [`Schema`] object
    pub async fn read(file: PathBuf) -> Result<(String, Schema)> {
        let yaml = read_to_string(&file)
            .await
            .context(format!("unable to read file `{}`", file.display()))?;

        let mut schema: Self = serde_yaml::from_str(&yaml)
            .context(format!("unable to deserialize file `{}`", file.display()))?;

        let title = file
            .file_name()
            .and_then(|name| {
                name.to_string_lossy()
                    .strip_suffix(".yaml")
                    .map(String::from)
            })
            .expect("all files to have a prefix");

        schema.schema = Some("https://stencila.org/meta.schema.json".to_string());
        schema.id = Some(format!("https://stencila.org/{title}.schema.json"));

        Ok((title, schema))
    }

    /// Check and normalize the schema
    ///
    /// This performs normalization on fields to make subsequent steps, as well as
    /// code generation easier.
    pub fn normalize(&mut self, name: &str, is_prop: bool) -> Result<()> {
        if !is_prop {
            let Some(title) = &mut self.title else {
                bail!("schema does not have a title")
            };
            if title != name {
                bail!("title is not the same as the name of file")
            }
        }

        let Some(description) = self.description.as_mut() else {
            bail!("schema does not have a description")
        };

        // Ensure description is a single line (comments can be used for more detailed, multi-line content)
        *description = description.replace('\n', " ").trim().to_string();

        for (name, property) in self.properties.iter_mut() {
            property.normalize(name, true)?;
        }

        Ok(())
    }

    /// Extend the schema by inheriting properties of it's parent
    ///
    /// Also inherits `required` and `core` from parent.
    pub fn extend(&self, name: &str, schemas: &mut BTreeMap<String, Schema>) -> Result<Schema> {
        let mut parents: Vec<Schema> = self
            .extends
            .iter()
            .map(|extend| {
                let mut parent = schemas
                    .get(extend)
                    .ok_or_else(|| eyre!("no schema matching `extends` keyword: {}", extend))?
                    .clone();
                if !parent.is_extended {
                    parent = parent.extend(extend, schemas)?;
                }
                Ok::<_, Report>(parent)
            })
            .try_collect()?;

        let mut extended = self.clone();

        let mut properties: IndexMap<String, Schema> = parents
            .iter()
            .flat_map(|parent| parent.properties.clone().into_iter())
            .chain(extended.properties.clone())
            .collect();
        let cores: Vec<String> = parents
            .iter_mut()
            .flat_map(|parent| std::mem::take(&mut parent.core).into_iter())
            .chain(extended.core)
            .collect();
        let requireds: Vec<String> = parents
            .iter_mut()
            .flat_map(|parent| std::mem::take(&mut parent.required).into_iter())
            .chain(extended.required)
            .collect();

        for (property_name, property) in properties.iter_mut() {
            if extended.properties.contains_key(property_name) {
                property.defined_on = name.to_string();
                if parents
                    .iter()
                    .flat_map(|parent| parent.properties.keys())
                    .contains(property_name)
                {
                    property.is_override = true;
                }
            } else {
                property.is_inherited = true;
            }

            if requireds.contains(property_name) {
                property.is_required = true;
            }
            if cores.contains(property_name) {
                property.is_core = true;
            }

            let is_array = property.is_array();
            let mut add_alias = |alias: String| {
                if alias != *property_name && !property.aliases.contains(&alias) {
                    property.aliases.push(alias);
                }
            };
            add_alias(property_name.to_kebab_case());
            add_alias(property_name.to_snake_case());
            if is_array {
                let singular = property_name.to_singular();
                add_alias(singular.clone());
                add_alias(singular.to_kebab_case());
                add_alias(singular.to_snake_case());
            }
        }

        extended.properties = properties;
        extended.required = requireds;
        extended.core = cores;
        extended.is_extended = true;

        schemas.insert(name.to_string(), extended.clone());

        Ok(extended)
    }

    pub fn is_primitive(&self) -> bool {
        self.r#type.is_some()
    }

    pub fn is_enumeration(&self) -> bool {
        self.extends.contains(&"Enumeration".to_string()) && self.any_of.is_some()
    }

    pub fn is_object(&self) -> bool {
        self.r#type.is_none() && self.any_of.is_none()
    }

    pub fn is_union(&self) -> bool {
        self.any_of.is_some()
    }

    pub fn is_array(&self) -> bool {
        matches!(self.r#type, Some(Type::Array))
    }
}

/// Deserialize an optional string or array of strings field into an `Vec<String>`
fn deserialize_string_or_array<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Debug, Deserialize)]
    #[serde(untagged)]
    enum StringOrArray {
        String(String),
        Array(Vec<String>),
    }
    // Try to deserialize the value as a single string or an array of strings
    match StringOrArray::deserialize(deserializer)? {
        StringOrArray::String(s) => Ok(vec![s]),
        StringOrArray::Array(arr) => {
            let result: Vec<String> = arr.into_iter().collect();
            Ok(result)
        }
    }
}

/// Set the JSON Schema as allowing for an optional string or array of strings
fn schema_string_or_array(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
    serde_json::from_value(json!({
        "anyOf": [
            {
                "type": "string"
            },
            {
                "type": "array",
                "items": {
                    "type": "string"
                }
            }
        ]
    }))
    .expect("invalid JSON Schema")
}

/// Serialize the `$ref` property with the `.schema.json` extension so that it
/// is valid in the published schema
fn serialize_ref<S>(value: &String, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.serialize_str(&format!("{value}.schema.json"))
}

fn serialize_ref_option<S>(value: &Option<String>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    match value {
        Some(r#ref) => serializer.serialize_str(&format!("{ref}.schema.json")),
        None => serializer.serialize_none(),
    }
}

/// Is a boolean true?
fn is_true(bool: &bool) -> bool {
    *bool
}

/// Is a boolean false?
fn is_false(bool: &bool) -> bool {
    !(*bool)
}
