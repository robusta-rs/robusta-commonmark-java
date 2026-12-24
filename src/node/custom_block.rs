use std::any::Any;

use super::{Node, Visitor};

/// A block that extensions can implement to define custom blocks (not part of the core specification).
///
/// `(custom as &dyn Any).downcast_ref::<T>()` finds out which one a node is.
pub trait CustomBlock: Any {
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

impl dyn CustomBlock {
    pub(crate) fn accept<'a, V: Visitor<'a> + ?Sized>(
        &'a self,
        node: &'a Node<'a>,
        visitor: &mut V,
    ) {
        visitor.visit_custom_block(node, self);
    }
}
