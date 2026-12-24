use std::cell::Cell;

use super::{Node, Visitor};

/// A heading, e.g.:
///
/// ```markdown
/// First heading
/// =============
///
/// ## Another heading
/// ```
///
/// See <https://spec.commonmark.org/0.31.2/#atx-headings> and <https://spec.commonmark.org/0.31.2/#setext-headings>.
#[derive(Default)]
pub struct Heading {
    level: Cell<usize>,
}

impl Heading {
    pub(crate) fn accept<'a, V: Visitor<'a> + ?Sized>(
        &'a self,
        node: &'a Node<'a>,
        visitor: &mut V,
    ) {
        visitor.visit_heading(node, self);
    }

    pub fn get_level(&self) -> usize {
        self.level.get()
    }

    pub fn set_level(&self, level: usize) {
        self.level.set(level);
    }
}
