//! Shared traversal for generated PatchNode implementations.

use eyre::{Result, bail};
use stencila_node_path::{NodePath, NodeSlot};
use stencila_node_type::NodeProperty;

use super::{Patch, PatchContext, PatchNode, PatchOp};
use crate::{PropertyDecl, ValueKind, editable};

/// Only these operations need dynamic dispatch. PatchNode itself includes
/// comparisons with Self and cannot be used as a trait object.
pub(crate) trait PatchTarget {
    fn find_target(&mut self, patch: &mut Patch, context: &mut PatchContext) -> Result<bool>;
    fn apply_op(
        &mut self,
        path: &mut NodePath,
        op: PatchOp,
        context: &mut PatchContext,
    ) -> Result<()>;
}

impl<T: PatchNode> PatchTarget for T {
    fn find_target(&mut self, patch: &mut Patch, context: &mut PatchContext) -> Result<bool> {
        self.patch(patch, context)
    }

    fn apply_op(
        &mut self,
        path: &mut NodePath,
        op: PatchOp,
        context: &mut PatchContext,
    ) -> Result<()> {
        self.apply(path, op, context)
    }
}

pub(crate) enum Field<'a> {
    Node(&'a mut dyn PatchTarget),
    Editable(&'a mut String),
}

/// Resolve a property without consuming any additional path segments.
/// The error names the struct where the property lookup failed.
pub(crate) trait PatchFields {
    fn field(&mut self, property: NodeProperty) -> Result<Field<'_>, &'static str>;
}

impl Patch {
    pub(super) fn apply_to(
        &mut self,
        node: &mut dyn PatchTarget,
        context: &mut PatchContext,
    ) -> Result<bool> {
        for (mut path, op) in self.ops.drain(..) {
            node.apply_op(&mut path, op, context)?;
        }
        Ok(true)
    }
}

impl PatchContext {
    pub(crate) fn patch_children(
        &mut self,
        node: &mut dyn PatchFields,
        patch: &mut Patch,
        direct: &[PropertyDecl],
        options: &[PropertyDecl],
    ) -> Result<bool> {
        for decl in direct.iter().chain(options) {
            // Scalar fields cannot contain a node ID. Direct calls on options
            // without an ID retain their ordinary field-by-field behaviour.
            if decl.property == NodeProperty::Authors
                || (patch.node_id.is_some() && decl.kind == ValueKind::Scalar)
            {
                continue;
            }
            let Ok(Field::Node(child)) = node.field(decl.property) else {
                continue;
            };
            if self.within_property(decl.property, |context| child.find_target(patch, context))? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(crate) fn apply_property(
        &mut self,
        node: &mut dyn PatchFields,
        name: &'static str,
        path: &mut NodePath,
        op: PatchOp,
    ) -> Result<()> {
        if matches!(op, PatchOp::Nothing) {
            return Ok(());
        }
        let Some(NodeSlot::Property(property)) = path.pop_front() else {
            bail!("Invalid empty patch path for `{name}`");
        };
        let field = match node.field(property) {
            Ok(field) => field,
            Err(owner) => bail!("Invalid property `{property}` for struct `{owner}`"),
        };
        self.enter_property(property);
        let result = match field {
            Field::Node(value) => value.apply_op(path, op, self),
            Field::Editable(text) => editable::apply(text, path, op),
        };
        self.exit_property();
        result
    }

    pub(crate) fn diff_property<T: PatchNode>(
        &mut self,
        property: NodeProperty,
        old: &T,
        new: &T,
    ) -> Result<()> {
        self.within_property(property, |context| old.diff(new, context))
    }

    pub(crate) fn diff_text(&mut self, property: NodeProperty, old: &str, new: &str) -> Result<()> {
        self.within_property(property, |context| editable::diff(old, new, context))
    }
}
