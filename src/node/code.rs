use std::cell::Cell;

use super::{Node, Visitor};

/// Inline code span, e.g.:
///
/// ```markdown
/// Some `inline code`
/// ```
///
/// See <https://spec.commonmark.org/0.31.2/#code-spans>.
#[derive(Default)]
pub struct Code<'a> {
    literal: Cell<&'a str>,
}

impl<'a> Code<'a> {
    pub fn new(literal: &'a str) -> Self {
        Self { literal: Cell::new(literal) }
    }

    pub(crate) fn accept<V: Visitor<'a> + ?Sized>(&'a self, node: &'a Node<'a>, visitor: &mut V) {
        visitor.visit_code(node, self);
    }

    /// The literal text in the code span (note that it's not necessarily the raw text between backticks, e.g. when
    /// spaces are stripped)
    pub fn get_literal(&self) -> &'a str {
        self.literal.get()
    }

    pub fn set_literal(&self, literal: &'a str) {
        self.literal.set(literal);
    }
}
