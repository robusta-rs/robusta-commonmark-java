use std::cell::Cell;

use super::{Node, Visitor};

/// An image, e.g.:
///
/// ```markdown
/// ![foo](/url "title")
/// ```
///
/// See <https://spec.commonmark.org/0.31.2/#images>.
#[derive(Default)]
pub struct Image<'a> {
    destination: Cell<&'a str>,
    title: Cell<Option<&'a str>>,
}

impl<'a> Image<'a> {
    pub fn new(destination: &'a str, title: Option<&'a str>) -> Self {
        Self { destination: Cell::new(destination), title: Cell::new(title) }
    }

    pub(crate) fn accept<V: Visitor<'a> + ?Sized>(&'a self, node: &'a Node<'a>, visitor: &mut V) {
        visitor.visit_image(node, self);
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

    pub(crate) fn to_string_attributes(&self) -> String {
        format!(
            "destination={}, title={}",
            self.get_destination(),
            self.get_title().unwrap_or("null")
        )
    }
}
