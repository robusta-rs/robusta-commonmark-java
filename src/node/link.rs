use std::cell::Cell;

use super::{Node, Visitor};

/// A link with a destination and an optional title; the link text is in child nodes.
///
/// Example for an inline link in a CommonMark document:
///
/// ```markdown
/// [link](/uri "title")
/// ```
///
/// The corresponding Link node would look like this:
///
/// - [`Link::get_destination`] returns `"/uri"`
/// - [`Link::get_title`] returns `"title"`
/// - A [`Text`](crate::node::Text) child node with a literal that is `"link"`
///
/// Note that the text in the link can contain inline formatting, so it could also contain an
/// [`Image`](crate::node::Image) or [`Emphasis`](crate::node::Emphasis), etc.
///
/// See <http://spec.commonmark.org/0.31.2/#links>.
#[derive(Default)]
pub struct Link<'a> {
    destination: Cell<&'a str>,
    title: Cell<Option<&'a str>>,
}

impl<'a> Link<'a> {
    pub fn new(destination: &'a str, title: Option<&'a str>) -> Self {
        Self { destination: Cell::new(destination), title: Cell::new(title) }
    }

    pub(crate) fn accept<V: Visitor<'a> + ?Sized>(&'a self, node: &'a Node<'a>, visitor: &mut V) {
        visitor.visit_link(node, self);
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
