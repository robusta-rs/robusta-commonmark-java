use std::cell::Cell;

use super::{Node, Visitor};

/// A thematic break, e.g. between text:
///
/// ```markdown
/// Some text
///
/// ___
///
/// Some other text.
/// ```
///
/// See <https://spec.commonmark.org/0.31.2/#thematic-breaks>.
#[derive(Default)]
pub struct ThematicBreak<'a> {
    literal: Cell<Option<&'a str>>,
}

impl<'a> ThematicBreak<'a> {
    pub(crate) fn accept<V: Visitor<'a> + ?Sized>(&'a self, node: &'a Node<'a>, visitor: &mut V) {
        visitor.visit_thematic_break(node, self);
    }

    /// The source literal that represents this node, if available.
    pub fn get_literal(&self) -> Option<&'a str> {
        self.literal.get()
    }

    pub fn set_literal(&self, literal: Option<&'a str>) {
        self.literal.set(literal);
    }
}
