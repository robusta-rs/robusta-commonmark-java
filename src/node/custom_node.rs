use std::any::Any;

use super::{Node, Visitor};

/// A node that extensions can implement to define custom nodes (not part of the core specification).
///
/// `(custom as &dyn Any).downcast_ref::<T>()` finds out which one a node is.
pub trait CustomNode: Any {
    /// The attributes that a node's `Display` shows, e.g. `literal=foo`.
    fn to_string_attributes(&self) -> String {
        String::new()
    }

    #[doc(hidden)]
    fn get_simple_name(&self) -> &'static str {
        let name = std::any::type_name::<Self>();
        name.rsplit("::").next().unwrap_or(name)
    }
}

impl dyn CustomNode {
    pub(crate) fn accept<'a, V: Visitor<'a> + ?Sized>(
        &'a self,
        node: &'a Node<'a>,
        visitor: &mut V,
    ) {
        visitor.visit_custom_node(node, self);
    }
}
