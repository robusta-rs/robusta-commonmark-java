use std::cell::Cell;

use super::{Node, Visitor};

/// Inline HTML element.
///
/// See <http://spec.commonmark.org/0.31.2/#raw-html>.
#[derive(Default)]
pub struct HtmlInline<'a> {
    literal: Cell<&'a str>,
}

impl<'a> HtmlInline<'a> {
    pub(crate) fn accept<V: Visitor<'a> + ?Sized>(&'a self, node: &'a Node<'a>, visitor: &mut V) {
        visitor.visit_html_inline(node, self);
    }

    pub fn get_literal(&self) -> &'a str {
        self.literal.get()
    }

    pub fn set_literal(&self, literal: &'a str) {
        self.literal.set(literal);
    }
}
