use std::cell::Cell;

use super::{Node, Visitor};

/// HTML block
///
/// See <http://spec.commonmark.org/0.31.2/#html-blocks>.
#[derive(Default)]
pub struct HtmlBlock<'a> {
    literal: Cell<&'a str>,
}

impl<'a> HtmlBlock<'a> {
    pub(crate) fn accept<V: Visitor<'a> + ?Sized>(&'a self, node: &'a Node<'a>, visitor: &mut V) {
        visitor.visit_html_block(node, self);
    }

    pub fn get_literal(&self) -> &'a str {
        self.literal.get()
    }

    pub fn set_literal(&self, literal: &'a str) {
        self.literal.set(literal);
    }
}
