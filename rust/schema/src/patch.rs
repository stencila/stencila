use std::{any::type_name, collections::HashMap, fmt::Debug, ops::Range};

use eyre::{Result, bail};
use itertools::Itertools;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value as JsonValue;

use stencila_format::Format;
use stencila_node_id::NodeId;
use stencila_node_path::{NodePath, NodeSlot};
use stencila_node_type::NodeProperty;

use crate::{
    Author, AuthorRole, AuthorRoleName, Block, Inline, Node, SuggestionBlock, TextOp, Timestamp,
};

pub(crate) mod fields;
mod vector;

/// Alignment gives one-sided IDs a near-maximum score so an exact ID
/// match still wins. Similarity ignores IDs that are present on only one side.
#[derive(Clone, Copy)]
pub(crate) enum Comparison {
    Similarity,
    Alignment,
}

impl Comparison {
    pub(crate) fn score<T: PatchNode>(
        self,
        old: &T,
        new: &T,
        context: &mut PatchContext,
    ) -> Result<f32> {
        match self {
            Self::Similarity => old.similarity(new, context),
            Self::Alignment => old.alignment(new, context),
        }
    }
}

pub(crate) fn same_id(old: &str, new: &str) -> bool {
    !old.is_empty() && old == new
}

/// Accumulate scores in field order without allocating a vector per comparison.
#[derive(Default)]
pub(crate) struct Similarity {
    sum: f32,
    count: usize,
}

impl Similarity {
    /// Return true for a durable identity match, which overrides all field scores.
    pub(crate) fn score_id(
        &mut self,
        old: &str,
        new: &str,
        mode: Comparison,
        min: f32,
        max: f32,
    ) -> bool {
        if same_id(old, new) {
            return true;
        }
        match (old.is_empty(), new.is_empty()) {
            (false, false) => self.push(min),
            (true, true) => {}
            _ if matches!(mode, Comparison::Alignment) => self.push((max - min).max(min)),
            _ => {}
        }
        false
    }

    pub(crate) fn push(&mut self, score: f32) {
        self.sum += score;
        self.count += 1;
    }

    pub(crate) fn mean_or(self, fallback: f32) -> f32 {
        if self.count == 0 {
            fallback
        } else {
            self.sum / self.count as f32
        }
    }
}

/// Assign authorship to a node
///
/// Intended to be used only to initialize authorship information
/// on an node that has none. Will overwrite any existing authorship.
pub fn authorship<T: PatchNode>(node: &mut T, authors: Vec<AuthorRole>) -> Result<()> {
    let mut context = PatchContext {
        authors: Some(authors),
        ..Default::default()
    };
    node.authorship(&mut context)
}

/// Merge `new` node into `old` node and record authorship of changes
///
/// This function combines calls to [`diff`] (to generate a patch)
/// and [`patch`] (to apply the patch).
pub fn merge<T: PatchNode + Debug>(
    old: &mut T,
    new: &T,
    format: Option<Format>,
    authors: Option<Vec<AuthorRole>>,
) -> Result<()> {
    let ops = diff(old, new, format, authors)?;
    patch(old, ops)
}

/// Generate the operations needed to patch `old` node into `new` node
pub fn diff<T: PatchNode>(
    old: &T,
    new: &T,
    format: Option<Format>,
    authors: Option<Vec<AuthorRole>>,
) -> Result<Patch> {
    // If no authors are supplied then try to use the authors of the new node
    let mut authors = authors.or_else(|| {
        new.authors().map(|authors| {
            authors
                .into_iter()
                .map(|author| author.into_author_role_same(AuthorRoleName::Writer))
                .collect_vec()
        })
    });

    // Ensure that each author role has a last_modified timestamp
    if let Some(roles) = authors.as_mut() {
        for role in roles {
            if role.last_modified.is_none() {
                role.last_modified = Some(Timestamp::now());
            }
        }
    }

    let mut context = PatchContext {
        format,
        ..Default::default()
    };
    old.diff(new, &mut context)?;
    let ops = context.ops;
    let format = context.format;

    Ok(Patch {
        ops,
        format,
        authors,
        ..Default::default()
    })
}

/// Apply a patch to a node and record authorship of changes
pub fn patch<T: PatchNode + Debug>(node: &mut T, mut patch: Patch) -> Result<()> {
    let mut context = PatchContext {
        format: patch.format.clone(),
        authors: patch.authors.clone(),
        ..Default::default()
    };

    // Apply the patch to the node
    let applied = node.patch(&mut patch, &mut context)?;
    if !applied {
        bail!("Patch was not applied:\n\n{patch:?}\n\n{node:?}")
    }

    // Apply any additional operations that were added to the
    // context while applying the patch's ops. Note:
    //  - operations must use a path from the root node (do not use ids.)
    //  - use a new default context so that authorship of the nodes in the
    //    additional ops is unchanged
    let additional_ops = context.ops;
    let mut context = PatchContext::default();
    for (mut path, op) in additional_ops {
        node.apply(&mut path, op, &mut context)?;
    }

    Ok(())
}

/// A context passed down to child nodes when walking across a node tree
/// during a call to `similarity`, `diff`, or `patch`
#[derive(Default)]
pub struct PatchContext {
    /// The current path on the depth first walk across nodes during a call to `diff`
    /// or during a call to `patch` (for use when calling `op_additional`).
    path: NodePath,

    /// The target paths and operations collected during a call to `diff` or during
    /// a call to `patch` (if `op_additional` is called).
    ops: Vec<(NodePath, PatchOp)>,

    /// The source format from which a patch is being generated
    pub format: Option<Format>,

    /// The authors to which authorship of changes will be assigned during a call to `patch`.
    authors: Option<Vec<AuthorRole>>,

    /// Whether authorship has been "taken" already in the current application of an operation
    /// during a call to `patch`.
    authors_taken: bool,
}

impl PatchContext {
    /// Whether the format associated with the patch is lossy
    pub fn format_is_lossy(&self) -> bool {
        self.format
            .as_ref()
            .map(|format| format.is_lossy())
            .unwrap_or(false)
    }

    /// Whether the format associated with the patch is lossless
    pub fn format_is_lossless(&self) -> bool {
        self.format
            .as_ref()
            .map(|format| format.is_lossless())
            .unwrap_or(true)
    }

    /// Whether the format associated with the patch is a Markdown flavour
    pub fn format_is_markdown_flavor(&self) -> bool {
        self.format
            .as_ref()
            .map(|format| format.is_markdown_flavor())
            .unwrap_or(false)
    }

    /// Run a function within a path
    ///
    /// Ensures that the path is always pushed onto and then popped off the
    /// context's path
    pub fn within_path<F, R>(&mut self, path: NodePath, func: F) -> R
    where
        F: Fn(&mut Self) -> R,
    {
        let pushed = path.len();
        for slot in path {
            self.path.push_back(slot);
        }

        let result = func(self);

        let len = self.path.len();
        if len > pushed {
            self.path.truncate(len - pushed);
        } else {
            self.path.clear();
        }

        result
    }

    /// Run a function within a property
    pub fn within_property<F, R>(&mut self, node_property: NodeProperty, mut func: F) -> R
    where
        F: FnMut(&mut Self) -> R,
    {
        self.path.push_back(NodeSlot::Property(node_property));
        let result = func(self);
        self.path.pop_back();

        result
    }

    /// Enter a property during the walk
    ///
    /// Must be followed by a call to `exit_property`. Prefer using `with_property`
    /// is possible.
    pub fn enter_property(&mut self, node_property: NodeProperty) -> &mut Self {
        self.path.push_back(NodeSlot::Property(node_property));
        self
    }

    /// Exit a property during the diff walk
    pub fn exit_property(&mut self) -> &mut Self {
        let popped = self.path.pop_back();
        debug_assert!(
            matches!(popped, Some(NodeSlot::Property(..))),
            "Expected property to be popped off path: {:?}, got {popped:?}",
            self.path
        );
        self
    }

    /// Run a function within an index
    pub fn within_index<F, R>(&mut self, index: usize, mut func: F) -> R
    where
        F: FnMut(&mut Self) -> R,
    {
        self.path.push_back(NodeSlot::Index(index));
        let result = func(self);
        self.path.pop_back();

        result
    }

    /// Enter an item in a vector during the diff walk
    ///
    /// Must be followed by a call to `exit_index`. Prefer using `with_index`
    /// is possible.
    pub fn enter_index(&mut self, index: usize) -> &mut Self {
        self.path.push_back(NodeSlot::Index(index));
        self
    }

    /// Exit an item in a vector during the diff walk
    pub fn exit_index(&mut self) -> &mut Self {
        let popped = self.path.pop_back();
        debug_assert!(
            matches!(popped, Some(NodeSlot::Index(..))),
            "Expected index to be popped off path: {:?}, got {popped:?}",
            self.path
        );
        self
    }

    /// Get a copy of the current path of the context
    pub fn path(&self) -> NodePath {
        self.path.clone()
    }

    /// Create a [`PatchOp::Set`] operation at the current path during the diff walk
    pub fn op_set(&mut self, value: PatchValue) -> &mut Self {
        self.ops.push((self.path.clone(), PatchOp::Set(value)));
        self
    }

    /// Create a [`PatchOp::Apply`] operation at the current path during the diff walk
    pub fn op_apply(&mut self, text_ops: Vec<TextOp>) -> &mut Self {
        self.ops.push((self.path.clone(), PatchOp::Apply(text_ops)));
        self
    }

    /// Create a [`PatchOp::Insert`] operation for the current path during the diff walk
    pub fn op_insert(&mut self, values: Vec<(usize, PatchValue)>) -> &mut Self {
        self.ops.push((self.path.clone(), PatchOp::Insert(values)));
        self
    }

    /// Create a [`PatchOp::Push`] operation for the current path during the diff walk
    pub fn op_push(&mut self, value: PatchValue) -> &mut Self {
        self.ops.push((self.path.clone(), PatchOp::Push(value)));
        self
    }

    /// Create a [`PatchOp::Append`] operation for the current path during the diff walk
    pub fn op_append(&mut self, values: Vec<PatchValue>) -> &mut Self {
        self.ops.push((self.path.clone(), PatchOp::Append(values)));
        self
    }

    /// Create a [`PatchOp::Replace`] operation for the current path during the diff walk
    pub fn op_replace(&mut self, values: Vec<(usize, PatchValue)>) -> &mut Self {
        self.ops.push((self.path.clone(), PatchOp::Replace(values)));
        self
    }

    /// Create a [`PatchOp::Move`] operation for the current path during the diff walk
    pub fn op_move(&mut self, indices: Vec<(usize, usize)>) -> &mut Self {
        self.ops.push((self.path.clone(), PatchOp::Move(indices)));
        self
    }

    /// Create a [`PatchOp::Copy`] operation for the current path during the diff walk
    pub fn op_copy(&mut self, indices: HashMap<usize, Vec<usize>>) -> &mut Self {
        self.ops.push((self.path.clone(), PatchOp::Copy(indices)));
        self
    }

    /// Create a [`PatchOp::Remove`] operation for the current path during the diff walk
    pub fn op_remove(&mut self, indices: Vec<usize>) -> &mut Self {
        self.ops.push((self.path.clone(), PatchOp::Remove(indices)));
        self
    }

    /// Create a [`PatchOp::Clear`] operation for the current path during the diff walk
    pub fn op_clear(&mut self) -> &mut Self {
        self.ops.push((self.path.clone(), PatchOp::Clear));
        self
    }

    /// Create an additional operation as a result of applying an operation
    ///
    /// The `path` must be relative to the root node.
    pub fn op_additional(&mut self, path: NodePath, op: PatchOp) -> &mut Self {
        self.ops.push((path, op));
        self
    }

    /// Update the authors of a node
    ///
    /// Called during calls to `authorship` and `patch` for nodes that have an `authors` property.
    ///
    /// # Parameters
    ///
    /// - `authors`: the `authors` property of the node
    ///
    /// - `take`: whether the authors of the context should be "taken"
    ///   (i.e. should NOT be applied to child nodes of the current node)
    ///
    /// - `overwrite`: whether to overwrite (i.e. reset) the current `authors` property of the node
    pub fn update_authors(
        &mut self,
        authors: &mut Option<Vec<Author>>,
        take: bool,
        overwrite: bool,
    ) -> bool {
        // Return early if context has no authors
        let Some(context_authors) = &self.authors else {
            return false;
        };

        // Return early if context authors already taken.
        if self.authors_taken {
            return false;
        }

        if overwrite || authors.is_none() {
            // Setting authorship or the node has no existing authors so set to the context's authors
            *authors = Some(
                context_authors
                    .clone()
                    .into_iter()
                    .map(Author::AuthorRole)
                    .collect(),
            );
        } else if let Some(existing_authors) = authors {
            // The node has existing authors: if an author role is already present
            // update `last_modified`, otherwise add the author role.
            for new_author_role in context_authors.iter() {
                let mut present = false;

                for existing_author in existing_authors.iter_mut() {
                    if let Author::AuthorRole(existing_author_role) = existing_author
                        && existing_author_role.author == new_author_role.author
                        && existing_author_role.role_name == new_author_role.role_name
                        && existing_author_role.format == new_author_role.format
                    {
                        existing_author_role.last_modified = new_author_role.last_modified.clone();

                        present = true;
                        break;
                    }
                }

                // Add the author role to the existing authors
                if !present {
                    existing_authors.push(Author::AuthorRole(new_author_role.clone()));
                }
            }
        }

        if take {
            self.authors_taken = true;
        }

        self.authors_taken
    }

    /// Release the hold on authors taken by this node in a previous call to `update_authors`
    pub fn release_authors(&mut self) {
        self.authors_taken = false;
    }

    /// Get the context authors but with a different role name
    pub fn authors_with_role(&self, role_name: AuthorRoleName) -> Option<Vec<AuthorRole>> {
        self.authors.as_ref().map(|authors| {
            authors
                .iter()
                .map(|author| AuthorRole {
                    role_name,
                    ..author.clone()
                })
                .collect()
        })
    }

    /// Create a patch to accept a suggestion with the context authors
    /// attributed as the acceptors.
    pub fn authors_as_acceptors(&self) -> Patch {
        Patch {
            ops: vec![(NodePath::new(), PatchOp::Nothing)],
            format: self.format.clone(),
            authors: self.authors_with_role(AuthorRoleName::Accepter),
            ..Default::default()
        }
    }

    /// Take the operations from the context
    pub fn ops(self) -> Vec<(NodePath, PatchOp)> {
        self.ops
    }
}

/// A patch for a node
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct Patch {
    /// The id of the node to which the `ops` should be applied
    pub node_id: Option<NodeId>,

    /// The operations which should be applied for the patch
    pub ops: Vec<(NodePath, PatchOp)>,

    /// The source format from which the patch was generated
    ///
    /// If `None` then the update is assumed to be programmatically generated
    /// internally, rather than from a source format.
    pub format: Option<Format>,

    /// The authors of the patch
    pub authors: Option<Vec<AuthorRole>>,

    /// Whether to compile the document after applying the patch
    ///
    /// If `lint` is `true` then this will be ignored (since linting
    /// involves compiling the document).
    pub compile: bool,

    /// Whether to lint the document after applying the patch
    pub lint: bool,

    /// Whether to execute the document after applying the patch
    pub execute: Option<Vec<NodeId>>,
}

impl Patch {
    /// Prepend the paths of the operations in the patch
    pub fn prepend_paths(&mut self, mut slots: Vec<NodeSlot>) {
        // Reverse order because pushing to the front
        slots.reverse();
        for (path, ..) in self.ops.iter_mut() {
            for slot in slots.iter() {
                path.push_front(slot.clone())
            }
        }
    }

    /// Apply the operations in the patch to a node
    pub fn apply<T>(&mut self, node: &mut T, context: &mut PatchContext) -> Result<bool>
    where
        T: PatchNode,
    {
        self.apply_to(node, context)
    }
}

/// A patch operation
///
/// These are generated during a call to `diff` and applied in a
/// call to `patch`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PatchOp {
    /// Set the value of a leaf node (e.g. a `String`) or `Option`
    Set(PatchValue),

    /// Decrement a value
    ///
    /// Used to increment numbers by one and switch booleans from
    /// false to true.
    Decrement,

    /// Increment a value
    ///
    /// Used to decrement numbers by one and switch booleans from
    /// true to false.
    Increment,

    /// Apply `TextOp`s to editable text
    Apply(Vec<TextOp>),

    /// Insert items into a vector
    Insert(Vec<(usize, PatchValue)>),

    /// Wrap items in a vector
    Wrap((Range<usize>, PatchValue, NodeProperty)),

    /// Push an item onto the end of a vector
    Push(PatchValue),

    /// Append items onto the end of a vector
    Append(Vec<PatchValue>),

    /// Replace items in a vector
    Replace(Vec<(usize, PatchValue)>),

    /// Move items within a vector (from, to)
    Move(Vec<(usize, usize)>),

    /// Copy items within a vector (from, to)
    Copy(HashMap<usize, Vec<usize>>),

    /// Remove items from a vector
    Remove(Vec<usize>),

    /// Clear a vector
    Clear,

    /// Accept a suggestion within an instruction
    Accept(NodeId),

    /// Archive a node (move it to the root node's archive)
    Archive,

    /// Delete a node (remove from the parent vector)
    Delete,

    /// Do no operation
    /// Used to be able to apply patches which only update
    /// the `authors` list of a node (e.g. when a node is accepted)
    Nothing,
}

/// A value in a patch operation
///
/// This enum allows use to store values in a patch operation so that
/// they can be used when applying that operation. It has variants for
/// the main union types in the Stencila Schema, and for those that are
/// often involved in patches for execution with a fallback
/// variant of a [`serde_json::Value`].
///
/// There is a `SuggestionBlock` variant because without it the JSON value
/// fallback is used which results in ids being lost.
///
/// Given how suggestions are added and then (optionally) executed, this is
/// undesirable because the execution patches do not get applied (because no node in the doc with
/// the correct id).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PatchValue {
    Inline(Inline),
    Block(Block),
    Node(Node),
    SuggestionBlock(SuggestionBlock),
    String(String),
    Json(JsonValue),
    None,
}

impl Default for PatchValue {
    fn default() -> Self {
        Self::Json(JsonValue::Null)
    }
}

/// A trait for diffing and patching nodes
pub trait PatchNode: Sized + Serialize + DeserializeOwned {
    /// Get the authors of the node
    fn authors(&self) -> Option<Vec<Author>> {
        None
    }

    /// Assign authorship to the node
    ///
    /// This default implementation does nothing. Nodes with
    /// an `authors` or `authorship` property should override this.
    #[allow(unused_variables)]
    fn authorship(&mut self, context: &mut PatchContext) -> Result<()> {
        Ok(())
    }

    /// Convert the node to a [`PatchValue`]
    ///
    /// This default implementation uses the fallback of marshalling to
    /// a [`serde_json::Value`]. This is avoided by overriding this
    /// method for types (such as [`Block`]) for which there is a corresponding
    /// variant in [`PatchValue`].
    fn to_value(&self) -> Result<PatchValue> {
        Ok(PatchValue::Json(serde_json::to_value(self)?))
    }

    /// Create a node of type `Self` from a [`PatchValue`]
    ///
    /// This default implementation assumes the [`PatchValue::Json`] variant.
    /// As for `to_value` this should be overridden for types that have a
    /// corresponding variant in [`PatchValue`].
    fn from_value(value: PatchValue) -> Result<Self> {
        match value {
            PatchValue::Json(json) => Ok(serde_json::from_value(json)?),
            _ => bail!("Invalid value for `{}`", type_name::<Self>()),
        }
    }

    /// Calculate the similarity between this node and another of the same type
    ///
    /// The similarity value should have a minimum of zero and a maximum of one.
    /// It should be non-zero for the same types and zero for different variants
    /// of an enum.
    #[allow(unused_variables)]
    fn similarity(&self, other: &Self, context: &mut PatchContext) -> Result<f32> {
        Ok(self.minimum_similarity())
    }

    /// Calculate the alignment score between this node and another of the same type
    ///
    /// This defaults to [`PatchNode::similarity`]. Implementations may override it
    /// when vector diffing needs an identity-oriented score that is distinct from
    /// content similarity.
    #[allow(unused_variables)]
    fn alignment(&self, other: &Self, context: &mut PatchContext) -> Result<f32> {
        self.similarity(other, context)
    }

    /// Whether alignment is backed by a durable identity match
    ///
    /// Vector diffing uses this to distinguish exact content-only matches from
    /// exact ID matches. The distinction lets unchanged id-less nodes keep the
    /// fast exact-match path, while off-position duplicate content is still
    /// allowed to lose to a same-position ID addition/removal. Implementations
    /// should return `true` only for a real identity match, not for equal content.
    #[allow(unused_variables)]
    fn alignment_is_identity(&self, other: &Self, context: &mut PatchContext) -> Result<bool> {
        Ok(false)
    }

    /// Whether this node type can align using a durable identity field
    ///
    /// This is intentionally separate from [`PatchNode::alignment_is_identity`]:
    /// id-less instances of an ID-capable type still need duplicate-content
    /// handling, while primitive values and other atom-like types should keep
    /// their exact off-position matches for copy/move detection.
    #[allow(unused_variables)]
    fn alignment_has_identity(&self, other: &Self, context: &mut PatchContext) -> Result<bool> {
        Ok(false)
    }

    /// The minimum similarity for nodes of the same type
    fn minimum_similarity(&self) -> f32 {
        0.00001
    }

    /// The maximum similarity
    fn maximum_similarity(&self) -> f32 {
        1.0
    }

    /// Generate the [`PatchOp`]s needed to transform this node into the other
    #[allow(unused_variables)]
    fn diff(&self, other: &Self, context: &mut PatchContext) -> Result<()> {
        Ok(())
    }

    /// Patch a node, or one of it's children
    ///
    /// If the `patch` has a `node_id` this method should apply the operations
    /// if the node has the same id and return `true`. Otherwise this should
    /// return false
    #[allow(unused_variables)]
    fn patch(&mut self, patch: &mut Patch, context: &mut PatchContext) -> Result<bool> {
        Ok(false)
    }

    /// Apply a [`PatchOp`] to a node at a path
    #[allow(unused_variables)]
    fn apply(
        &mut self,
        path: &mut NodePath,
        op: PatchOp,
        context: &mut PatchContext,
    ) -> Result<()> {
        Ok(())
    }
}

// Implementation for simple "atomic" types not in schema
macro_rules! atom {
    ($type:ty, $decrement:expr, $increment:expr) => {
        impl PatchNode for $type {
            fn to_value(&self) -> Result<PatchValue> {
                Ok(PatchValue::Json(serde_json::to_value(self)?))
            }

            fn from_value(value: PatchValue) -> Result<Self> {
                match value {
                    PatchValue::Json(json) => Ok(serde_json::from_value(json)?),
                    _ => bail!("Invalid value for `{}`", type_name::<Self>()),
                }
            }

            fn similarity(&self, other: &Self, _context: &mut PatchContext) -> Result<f32> {
                // Note non-zero similarity if unequal because types are
                // the same. At present it does not seem to be necessary to do
                // anything more sophisticated (e.g. proportional difference for numbers)
                Ok(if other == self {
                    self.maximum_similarity()
                } else {
                    self.minimum_similarity()
                })
            }

            fn diff(&self, other: &Self, context: &mut PatchContext) -> Result<()> {
                if other != self {
                    context.op_set(other.to_value()?);
                }
                Ok(())
            }

            fn patch(&mut self, patch: &mut Patch, context: &mut PatchContext) -> Result<bool> {
                if patch.node_id.is_some() {
                    return Ok(false);
                }

                patch.apply(self, context)
            }

            fn apply(
                &mut self,
                path: &mut NodePath,
                op: PatchOp,
                _context: &mut PatchContext,
            ) -> Result<()> {
                if !path.is_empty() {
                    bail!("Invalid path `{path:?}` for an atom primitive");
                }

                if matches!(op, PatchOp::Decrement) {
                    ($decrement)(self);
                } else if matches!(op, PatchOp::Increment) {
                    ($increment)(self);
                } else if let PatchOp::Set(value) = op {
                    *self = Self::from_value(value)?;
                } else {
                    bail!("Invalid op for `{}`", type_name::<Self>());
                }

                Ok(())
            }
        }
    };
}
atom!(bool, |x: &mut bool| *x = false, |x: &mut bool| *x = true);
atom!(
    i32,
    |x: &mut i32| *x = x.saturating_sub(1),
    |x: &mut i32| *x = x.saturating_add(1)
);
atom!(
    i64,
    |x: &mut i64| *x = x.saturating_sub(1),
    |x: &mut i64| *x = x.saturating_add(1)
);
atom!(
    u64,
    |x: &mut u64| *x = x.saturating_sub(1),
    |x: &mut u64| *x = x.saturating_add(1)
);
atom!(f64, |x: &mut f64| *x -= -1., |x: &mut f64| *x += 1.);

// Implementation for `String` properties
impl PatchNode for String {
    fn to_value(&self) -> Result<PatchValue> {
        Ok(PatchValue::String(self.clone()))
    }

    fn from_value(value: PatchValue) -> Result<Self> {
        match value {
            PatchValue::String(value) => Ok(value),
            PatchValue::Json(value) => match value {
                serde_json::Value::String(string) => Ok(string),
                _ => Ok(value.to_string()),
            },
            PatchValue::Node(Node::String(value)) => Ok(value),
            _ => bail!("Invalid value `{value:?}` for string"),
        }
    }

    fn similarity(&self, other: &Self, _context: &mut PatchContext) -> Result<f32> {
        Ok(if other == self {
            self.maximum_similarity()
        } else {
            self.minimum_similarity()
        })
    }

    fn diff(&self, other: &Self, context: &mut PatchContext) -> Result<()> {
        if other != self {
            context.op_set(other.to_value()?);
        }
        Ok(())
    }

    fn patch(&mut self, patch: &mut Patch, context: &mut PatchContext) -> Result<bool> {
        if patch.node_id.is_some() {
            return Ok(false);
        }

        patch.apply(self, context)
    }

    fn apply(
        &mut self,
        path: &mut NodePath,
        op: PatchOp,
        _context: &mut PatchContext,
    ) -> Result<()> {
        let PatchOp::Set(value) = op else {
            bail!("Invalid op for `String`");
        };

        if !path.is_empty() {
            bail!("Invalid path `{path:?}` for String");
        }

        *self = Self::from_value(value)?;

        Ok(())
    }
}

// Implementation for boxed properties
impl<T> PatchNode for Box<T>
where
    T: PatchNode,
{
    fn authorship(&mut self, context: &mut PatchContext) -> Result<()> {
        self.as_mut().authorship(context)
    }

    fn to_value(&self) -> Result<PatchValue> {
        self.as_ref().to_value()
    }

    fn from_value(value: PatchValue) -> Result<Self> {
        Ok(Self::new(T::from_value(value)?))
    }

    fn similarity(&self, other: &Self, context: &mut PatchContext) -> Result<f32> {
        self.as_ref().similarity(other, context)
    }

    fn alignment(&self, other: &Self, context: &mut PatchContext) -> Result<f32> {
        self.as_ref().alignment(other, context)
    }

    fn alignment_is_identity(&self, other: &Self, context: &mut PatchContext) -> Result<bool> {
        self.as_ref().alignment_is_identity(other, context)
    }

    fn alignment_has_identity(&self, other: &Self, context: &mut PatchContext) -> Result<bool> {
        self.as_ref().alignment_has_identity(other, context)
    }

    fn diff(&self, other: &Self, context: &mut PatchContext) -> Result<()> {
        self.as_ref().diff(other, context)
    }

    fn patch(&mut self, patch: &mut Patch, context: &mut PatchContext) -> Result<bool> {
        self.as_mut().patch(patch, context)
    }

    fn apply(
        &mut self,
        path: &mut NodePath,
        op: PatchOp,
        context: &mut PatchContext,
    ) -> Result<()> {
        self.as_mut().apply(path, op, context)
    }
}

// Implementation for optional properties
impl<T> PatchNode for Option<T>
where
    T: PatchNode + Serialize + DeserializeOwned + Default,
{
    fn to_value(&self) -> Result<PatchValue> {
        match self {
            Some(value) => value.to_value(),
            None => Ok(PatchValue::None),
        }
    }

    fn from_value(value: PatchValue) -> Result<Self> {
        match value {
            PatchValue::None | PatchValue::Json(serde_json::Value::Null) => Ok(None),
            _ => T::from_value(value).map(Some),
        }
    }

    fn authorship(&mut self, context: &mut PatchContext) -> Result<()> {
        match self {
            Some(value) => value.authorship(context),
            None => Ok(()),
        }
    }

    fn similarity(&self, other: &Self, context: &mut PatchContext) -> Result<f32> {
        match (self, other) {
            (Some(me), Some(other)) => me.similarity(other, context),
            (None, None) => Ok(1.0),
            _ => Ok(0.0),
        }
    }

    fn alignment(&self, other: &Self, context: &mut PatchContext) -> Result<f32> {
        match (self, other) {
            (Some(me), Some(other)) => me.alignment(other, context),
            (None, None) => Ok(1.0),
            _ => Ok(0.0),
        }
    }

    fn alignment_is_identity(&self, other: &Self, context: &mut PatchContext) -> Result<bool> {
        match (self, other) {
            (Some(me), Some(other)) => me.alignment_is_identity(other, context),
            _ => Ok(false),
        }
    }

    fn alignment_has_identity(&self, other: &Self, context: &mut PatchContext) -> Result<bool> {
        match (self, other) {
            (Some(me), Some(other)) => me.alignment_has_identity(other, context),
            _ => Ok(false),
        }
    }

    fn diff(&self, other: &Self, context: &mut PatchContext) -> Result<()> {
        match (self, other) {
            (Some(me), Some(other)) => {
                me.diff(other, context)?;
            }
            (None, Some(other)) => {
                context.op_set(other.to_value()?);
            }
            (Some(..), None) => {
                context.op_set(PatchValue::None);
            }
            _ => {}
        };

        Ok(())
    }

    fn patch(&mut self, patch: &mut Patch, context: &mut PatchContext) -> Result<bool> {
        match self {
            Some(value) => value.patch(patch, context),
            None => Ok(false), // Patch was not applied
        }
    }

    fn apply(
        &mut self,
        path: &mut NodePath,
        op: PatchOp,
        context: &mut PatchContext,
    ) -> Result<()> {
        if path.is_empty() {
            if let PatchOp::Set(value) = op {
                *self = Self::from_value(value)?;
                return Ok(());
            }

            // Some operations make sense to apply to `None` (they simply start with default value)
            if self.is_none()
                && matches!(
                    op,
                    PatchOp::Increment
                        | PatchOp::Decrement
                        | PatchOp::Append(..)
                        | PatchOp::Push(..)
                )
            {
                let mut value = T::default();
                value.apply(path, op, context)?;
                *self = Some(value);
                return Ok(());
            }
        }

        if let Some(value) = self {
            value.apply(path, op, context)?;
        } else {
            bail!("Invalid op for option: {op:?}");
        }

        Ok(())
    }
}

// Implementation for vector properties
impl<T> PatchNode for Vec<T>
where
    T: PatchNode + Clone,
{
    fn authorship(&mut self, context: &mut PatchContext) -> Result<()> {
        for item in self.iter_mut() {
            item.authorship(context)?;
        }

        Ok(())
    }

    #[allow(unused_variables)]
    fn similarity(&self, other: &Self, context: &mut PatchContext) -> Result<f32> {
        // TODO: this sub-optimal for things like paragraphs For example,
        // think about a paragraph that has had a `Strong` node inserted into it,
        // thereby going from length 1 to length 3. Maybe write a custom similarity
        // method for Vec<Inline> that deals with that.

        let num = self.len().max(other.len());
        let mut sum = 0.0;
        for index in 0..num {
            if let (Some(me), Some(other)) = (self.get(index), other.get(index)) {
                sum += me.similarity(other, context)?;
            }
        }

        Ok((sum / (num as f32)).max(self.minimum_similarity()))
    }

    fn alignment(&self, other: &Self, context: &mut PatchContext) -> Result<f32> {
        let num = self.len().max(other.len());
        let mut sum = 0.0;
        for index in 0..num {
            if let (Some(me), Some(other)) = (self.get(index), other.get(index)) {
                sum += me.alignment(other, context)?;
            }
        }

        Ok((sum / (num as f32)).max(self.minimum_similarity()))
    }

    fn diff(&self, other: &Self, context: &mut PatchContext) -> Result<()> {
        vector::diff(
            &(self.as_slice(), other.as_slice()),
            self.len(),
            other.len(),
            context,
        )
    }

    fn patch(&mut self, patch: &mut Patch, context: &mut PatchContext) -> Result<bool> {
        if patch.node_id.is_none() {
            // Apply patch here
            return patch.apply(self, context);
        }

        // Try to apply patches to children
        for (index, child) in self.iter_mut().enumerate() {
            if context.within_index(index, |context| child.patch(patch, context))? {
                return Ok(true); // Patch was applied
            }
        }

        Ok(false) // Patch was not applied
    }

    fn apply(
        &mut self,
        path: &mut NodePath,
        op: PatchOp,
        context: &mut PatchContext,
    ) -> Result<()> {
        vector::apply(self, path, op, context)
    }
}
