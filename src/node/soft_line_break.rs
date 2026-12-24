use super::{Node, Visitor};

/// A soft line break (as opposed to a [`HardLineBreak`](crate::node::HardLineBreak)), e.g. between:
///
/// ```markdown
/// foo
/// bar
/// ```
///
/// See <https://spec.commonmark.org/0.31.2/#soft-line-breaks>.
#[derive(Default)]
pub struct SoftLineBreak;

impl SoftLineBreak {
    pub(crate) fn accept<'a, V: Visitor<'a> + ?Sized>(
        &'a self,
        node: &'a Node<'a>,
        visitor: &mut V,
    ) {
        visitor.visit_soft_line_break(node, self);
    }
}
