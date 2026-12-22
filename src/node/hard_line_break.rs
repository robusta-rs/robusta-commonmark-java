use super::{Node, Visitor};

#[derive(Default)]
pub struct HardLineBreak;

impl HardLineBreak {
    pub(crate) fn accept<'a, V: Visitor<'a> + ?Sized>(
        &'a self,
        node: &'a Node<'a>,
        visitor: &mut V,
    ) {
        visitor.visit_hard_line_break(node, self);
    }
}
