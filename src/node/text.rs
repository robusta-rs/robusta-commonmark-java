use std::cell::Cell;

use super::{Node, Visitor};

/// A text node, e.g. in:
///
/// ```markdown
/// foo *bar*
/// ```
///
/// The `foo ` is a text node, and the `bar` inside the emphasis is also a text node.
///
/// See <https://spec.commonmark.org/0.31.2/#textual-content>.
#[derive(Default)]
pub struct Text<'a> {
    literal: Cell<&'a str>,
}

impl<'a> Text<'a> {
    pub fn new(literal: &'a str) -> Self {
        Self { literal: Cell::new(literal) }
    }

    pub(crate) fn accept<V: Visitor<'a> + ?Sized>(&'a self, node: &'a Node<'a>, visitor: &mut V) {
        visitor.visit_text(node, self);
    }

    pub fn get_literal(&self) -> &'a str {
        self.literal.get()
    }

    pub fn set_literal(&self, literal: &'a str) {
        self.literal.set(literal);
    }

    pub(crate) fn to_string_attributes(&self) -> String {
        format!("literal={}", self.get_literal())
    }
}
