use std::any::Any;

use crate::node::{CustomBlock, Node, NodeData};

use super::AlertTitle;

/// Alert block for highlighting important information using `[!TYPE]` syntax.
///
/// See [`AlertTitle`].
pub struct Alert {
    r#type: String,
}

impl CustomBlock for Alert {}

impl Alert {
    pub fn new(r#type: String) -> Self {
        Self { r#type }
    }

    pub fn get_type(&self) -> &str {
        &self.r#type
    }

    /// Whether this alert, whose node is `node`, has any body content (not including the title).
    ///
    /// Examples where this would be `true`:
    ///
    /// ```markdown
    /// > [!NOTE]
    /// > Body text
    /// ```
    ///
    /// ```markdown
    /// > [!NOTE] Custom title
    /// > Body text
    /// ```
    ///
    /// Examples where this would be `false`:
    ///
    /// ```markdown
    /// > [!NOTE]
    /// ```
    ///
    /// ```markdown
    /// > [!NOTE]
    /// >
    /// >
    /// ```
    ///
    /// ```markdown
    /// > [!NOTE] Custom title
    /// ```
    pub fn has_body<'a>(&self, node: &'a Node<'a>) -> bool {
        let first = node.get_first_child();
        match first.map(Node::data) {
            Some(NodeData::CustomNode(custom_node))
                if (&**custom_node as &dyn Any).is::<AlertTitle>() =>
            {
                // Body exists if there's a sibling after `AlertTitle`
                first.and_then(Node::get_next).is_some()
            }
            // Body exists if there are any children
            _ => first.is_some(),
        }
    }
}
