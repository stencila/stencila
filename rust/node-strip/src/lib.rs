//! Provides a `NodeStrip` trait for stripping properties from nodes

use std::{collections::HashMap, fmt::Display};

use clap::ValueEnum;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

pub use stencila_node_strip_derive::StripNode;

/// Strip properties from a node and its descendants
pub fn strip<T>(node: &mut T, targets: StripTargets)
where
    T: StripNode,
{
    node.strip(&targets);
}

/// Strip all non-content properties from a node and its descendants
///
/// Does not strip [`StripScope::Content`] or [`StripScope::Code`].
pub fn strip_non_content<T>(node: &mut T)
where
    T: StripNode,
{
    strip(
        node,
        StripTargets::scopes(vec![
            StripScope::Authors,
            StripScope::Metadata,
            StripScope::Archive,
            StripScope::Temporary,
            StripScope::Compilation,
            StripScope::Execution,
            StripScope::Output,
        ]),
    );
}

/// Predefined scopes for properties to be stripped across node types
#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StripScope {
    /// Strip authorship properties of nodes
    Authors,

    /// Strip metadata properties of nodes
    Metadata,

    /// Strip content properties of nodes
    Content,

    /// Strip archive properties of nodes
    Archive,

    /// Strip temporary properties of nodes
    Temporary,

    /// Strip code properties of executable nodes
    ///
    /// Includes any properties that define the execution of a node e.g.
    ///
    /// - `code` and `programmingLanguage` of any `CodeExecutable` node
    /// - `source` of a `Include` or `Call` node
    Code,

    /// Strip compilation related properties of executable nodes
    ///
    /// Includes any properties that record the compilation state of a node e.g.
    ///
    /// - `compilationDigest` of any `Executable` node
    /// - `directory` of a `PromptBlock` node
    Compilation,

    /// Strip execution related properties of executable nodes
    ///
    /// Includes any properties that record the execution state of a node e.g.
    ///
    /// - `executionCount` of any `Executable` node
    Execution,

    /// Strip output properties of executable nodes
    ///
    /// Includes any properties that are the result of executing a node e.g.
    ///
    /// - `outputs` of a `CodeChunk` node
    /// - `output` of a `CodeExpression` node
    /// - `content` of a `Include` or `Call` node
    Output,

    /// Strip timestamp properties
    ///
    /// Includes `AuthorRole.lastModified` and the `executionEnded` property
    /// of executable nodes. Useful for making test snapshots deterministic.
    Timestamps,
}

/// The target properties for the strip
#[derive(Clone, Default)]
pub struct StripTargets {
    /// Scopes defining which properties of nodes should be stripped
    pub scopes: Vec<StripScope>,

    /// Types of nodes to strip
    ///
    /// A list of node types to remove e.g. "ExecutionError"
    pub types: Vec<String>,

    /// Properties of nodes to strip
    ///
    /// A list of type/property names to remove e.g. "CodeChunk.errors".
    /// Use `scopes` over `properties` if possible.
    pub properties: Vec<String>,
}

impl StripTargets {
    /// Match the scopes and both spellings of a generated property.
    #[doc(hidden)]
    pub fn matches_field(&self, name: &str, qualified: &str, scopes: &[StripScope]) -> bool {
        scope_mask(&self.scopes) & scope_mask(scopes) != 0 || self.matches_property(name, qualified)
    }

    fn matches_property(&self, name: &str, qualified: &str) -> bool {
        self.properties
            .iter()
            .any(|prop| prop == name || prop == qualified)
    }

    /// Create a new set of strip targets
    pub fn new(scopes: Vec<StripScope>, types: Vec<String>, properties: Vec<String>) -> Self {
        Self {
            scopes,
            types,
            properties,
        }
    }

    /// Strip a single scope
    pub fn scope(scope: StripScope) -> Self {
        Self {
            scopes: vec![scope],
            ..Default::default()
        }
    }

    /// Strip several scopes
    pub fn scopes(scopes: Vec<StripScope>) -> Self {
        Self {
            scopes,
            ..Default::default()
        }
    }
}

// Both the runtime targets and the compile-time field descriptors use the
// same mapping. Keep StripTargets editable between traversals.
const fn scope_mask(scopes: &[StripScope]) -> u16 {
    let mut mask = 0;
    let mut index = 0;
    while index < scopes.len() {
        mask |= 1 << (scopes[index] as u8);
        index += 1;
    }
    mask
}

/// One set of prepared targets shared by all descendants.
#[doc(hidden)]
pub struct StripContext<'a> {
    targets: &'a StripTargets,
    mask: u16,
}

impl<'a> StripContext<'a> {
    pub fn new(targets: &'a StripTargets) -> Self {
        Self {
            targets,
            mask: scope_mask(&targets.scopes),
        }
    }

    pub fn matches(&self, qualified: &str, mask: u16) -> bool {
        if self.mask & mask != 0 {
            return true;
        }
        if self.targets.properties.is_empty() {
            return false;
        }
        let name = qualified
            .split_once('.')
            .map_or(qualified, |(_, name)| name);
        self.targets.matches_property(name, qualified)
    }

    pub fn optional<T: StripNode>(&self, qualified: &str, mask: u16, value: &mut Option<T>) {
        if let Some(child) = value {
            if self.matches(qualified, mask) {
                *value = None;
            } else if !T::IS_LEAF {
                child.strip_with(self);
            }
        }
    }
}

pub trait StripNode: Sized {
    /// Strip a node.
    fn strip(&mut self, _targets: &StripTargets) -> &mut Self {
        self
    }

    /// Hand-written implementations that only override strip still receive
    /// the original targets when visited inside a generated node.
    #[doc(hidden)]
    fn strip_with(&mut self, context: &StripContext<'_>) {
        self.strip(context.targets);
    }

    #[doc(hidden)]
    const IS_LEAF: bool = false;
}

macro_rules! leaves {
    ($($ty:ty),*) => {
        $(impl StripNode for $ty {
            const IS_LEAF: bool = true;
        })*
    };
}

leaves!(bool, i64, u64, f64, String);

macro_rules! strip_root {
    () => {
        fn strip(&mut self, targets: &StripTargets) -> &mut Self {
            self.strip_with(&StripContext::new(targets));
            self
        }
    };
}

impl<T: StripNode> StripNode for Box<T> {
    strip_root!();

    fn strip_with(&mut self, context: &StripContext<'_>) {
        self.as_mut().strip_with(context);
    }
}

impl<T: StripNode> StripNode for Option<T> {
    strip_root!();

    fn strip_with(&mut self, context: &StripContext<'_>) {
        if let Some(value) = self {
            value.strip_with(context);
        }
    }
}

impl<T: StripNode + Display> StripNode for Vec<T> {
    strip_root!();

    fn strip_with(&mut self, context: &StripContext<'_>) {
        let types = &context.targets.types;
        if !types.is_empty() {
            self.retain(|child| !types.contains(&child.to_string()));
        }
        if !T::IS_LEAF {
            for node in self {
                node.strip_with(context);
            }
        }
    }
}

impl<T: StripNode> StripNode for HashMap<String, T> {
    strip_root!();

    fn strip_with(&mut self, context: &StripContext<'_>) {
        if !T::IS_LEAF {
            for node in self.values_mut() {
                node.strip_with(context);
            }
        }
    }
}

impl<T: StripNode + Display> StripNode for IndexMap<String, T> {
    strip_root!();

    fn strip_with(&mut self, context: &StripContext<'_>) {
        let types = &context.targets.types;
        if !types.is_empty() {
            self.retain(|_, child| !types.contains(&child.to_string()));
        }
        if !T::IS_LEAF {
            for node in self.values_mut() {
                node.strip_with(context);
            }
        }
    }
}
