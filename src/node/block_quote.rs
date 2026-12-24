use super::{Node, Visitor};

/// A block quote, e.g.:
///
/// ```markdown
/// > Some quoted text
/// ```
///
/// Note that child nodes are themselves blocks, e.g. [`Paragraph`](crate::node::Paragraph),
/// [`ListBlock`](crate::node::ListBlock) etc.
///
/// See <https://spec.commonmark.org/0.31.2/#block-quotes>.
#[derive(Default)]
pub struct BlockQuote;

impl BlockQuote {
    pub(crate) fn accept<'a, V: Visitor<'a> + ?Sized>(
        &'a self,
        node: &'a Node<'a>,
        visitor: &mut V,
    ) {
        visitor.visit_block_quote(node, self);
    }
}
