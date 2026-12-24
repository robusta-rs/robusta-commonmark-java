use std::cell::Cell;

use super::{Node, Visitor};

/// A link reference definition, e.g.:
///
/// ```markdown
/// [foo]: /url "title"
/// ```
///
/// They can be referenced anywhere else in the document to produce a link using `[foo]`. The definitions themselves are
/// usually not rendered in the final output.
///
/// See <https://spec.commonmark.org/0.31.2/#link-reference-definition>.
#[derive(Default)]
pub struct LinkReferenceDefinition<'a> {
    label: Cell<&'a str>,
    destination: Cell<&'a str>,
    title: Cell<Option<&'a str>>,
}

impl<'a> LinkReferenceDefinition<'a> {
    pub fn new(label: &'a str, destination: &'a str, title: Option<&'a str>) -> Self {
        Self {
            label: Cell::new(label),
            destination: Cell::new(destination),
            title: Cell::new(title),
        }
    }

    pub fn get_label(&self) -> &'a str {
        self.label.get()
    }

    pub fn set_label(&self, label: &'a str) {
        self.label.set(label);
    }

    pub fn get_destination(&self) -> &'a str {
        self.destination.get()
    }

    pub fn set_destination(&self, destination: &'a str) {
        self.destination.set(destination);
    }

    pub fn get_title(&self) -> Option<&'a str> {
        self.title.get()
    }

    pub fn set_title(&self, title: Option<&'a str>) {
        self.title.set(title);
    }

    pub(crate) fn accept<V: Visitor<'a> + ?Sized>(&'a self, node: &'a Node<'a>, visitor: &mut V) {
        visitor.visit_link_reference_definition(node, self);
    }
}
