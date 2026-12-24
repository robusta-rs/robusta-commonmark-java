use std::cell::Cell;

use super::{Delimited, Node, Visitor};

/// Emphasis, e.g.:
///
/// ```markdown
/// Some *emphasis* or _emphasis_
/// ```
///
/// See <https://spec.commonmark.org/0.31.2/#emphasis-and-strong-emphasis>.
#[derive(Default)]
pub struct Emphasis<'a> {
    delimiter: Cell<Option<&'a str>>,
}

impl<'a> Emphasis<'a> {
    pub fn new(delimiter: &'a str) -> Self {
        Self { delimiter: Cell::new(Some(delimiter)) }
    }

    pub fn set_delimiter(&self, delimiter: &'a str) {
        self.delimiter.set(Some(delimiter));
    }

    pub(crate) fn accept<V: Visitor<'a> + ?Sized>(&'a self, node: &'a Node<'a>, visitor: &mut V) {
        visitor.visit_emphasis(node, self);
    }
}

impl Delimited for Emphasis<'_> {
    fn get_opening_delimiter(&self) -> Option<&str> {
        self.delimiter.get()
    }

    fn get_closing_delimiter(&self) -> Option<&str> {
        self.delimiter.get()
    }
}
