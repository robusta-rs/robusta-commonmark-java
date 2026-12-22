use std::cell::Cell;

use super::{Node, Visitor};

#[derive(Default)]
pub struct IndentedCodeBlock<'a> {
    literal: Cell<&'a str>,
}

impl<'a> IndentedCodeBlock<'a> {
    pub(crate) fn accept<V: Visitor<'a> + ?Sized>(&'a self, node: &'a Node<'a>, visitor: &mut V) {
        visitor.visit_indented_code_block(node, self);
    }

    pub fn get_literal(&self) -> &'a str {
        self.literal.get()
    }

    pub fn set_literal(&self, literal: &'a str) {
        self.literal.set(literal);
    }
}
