use super::{Node, Visitor};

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
