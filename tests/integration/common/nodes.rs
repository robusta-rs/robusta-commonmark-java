use std::any::Any;

use robusta_commonmark_java::node::{Node, NodeData};

pub fn get_children<'a>(parent: &'a Node<'a>) -> Vec<&'a Node<'a>> {
    std::iter::successors(parent.get_first_child(), |child| child.get_next()).collect()
}

/// Recursively finds the first node that `cast` accepts within the children of the specified node.
pub fn find<'a, T: ?Sized>(
    parent: &'a Node<'a>,
    cast: fn(&'a Node<'a>) -> Option<&'a T>,
) -> Option<&'a T> {
    get_children(parent).into_iter().find_map(|node| cast(node).or_else(|| find(node, cast)))
}

/// Casts a node that an extension adds to its class.
pub fn as_custom<'a, T: 'static>(node: &'a Node<'a>) -> Option<&'a T> {
    let custom: &dyn Any = match node.data() {
        NodeData::CustomBlock(custom_block) => &**custom_block,
        NodeData::CustomNode(custom_node) => &**custom_node,
        _ => return None,
    };
    custom.downcast_ref()
}
