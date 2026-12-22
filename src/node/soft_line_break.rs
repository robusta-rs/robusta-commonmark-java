use super::{Node, Visitor};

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
