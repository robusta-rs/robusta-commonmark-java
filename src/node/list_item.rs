use std::cell::Cell;

use super::{Node, Visitor};

/// A child of a [`ListBlock`](crate::node::ListBlock), containing other blocks (e.g.
/// [`Paragraph`](crate::node::Paragraph), other lists, etc).
///
/// Note that a list item can't directly contain [`Text`](crate::node::Text), it needs to be:
/// [`ListItem`] : [`Paragraph`](crate::node::Paragraph) : [`Text`](crate::node::Text).
/// If you want a list that is rendered tightly, create a list with
/// [`ListBlock::set_tight`](crate::node::ListBlock::set_tight).
///
/// See <https://spec.commonmark.org/0.31.2/#list-items>.
#[derive(Default)]
pub struct ListItem {
    marker_indent: Cell<Option<usize>>,
    content_indent: Cell<Option<usize>>,
}

impl ListItem {
    pub(crate) fn accept<'a, V: Visitor<'a> + ?Sized>(
        &'a self,
        node: &'a Node<'a>,
        visitor: &mut V,
    ) {
        visitor.visit_list_item(node, self);
    }

    /// Returns the indent of the marker such as "-" or "1." in columns (spaces or tab stop of 4) if available.
    ///
    /// Some examples and their marker indent:
    ///
    /// - `- Foo`: 0
    /// - ` - Foo`: 1
    /// - `  1. Foo`: 2
    pub fn get_marker_indent(&self) -> Option<usize> {
        self.marker_indent.get()
    }

    pub fn set_marker_indent(&self, marker_indent: Option<usize>) {
        self.marker_indent.set(marker_indent);
    }

    /// Returns the indent of the content in columns (spaces or tab stop of 4) if available. The content indent is counted
    /// from the beginning of the line and includes the marker on the first line.
    ///
    /// Some examples and their content indent:
    ///
    /// - `- Foo`: 2
    /// - ` - Foo`: 3
    /// - `  1. Foo`: 5
    ///
    /// Note that subsequent lines in the same list item need to be indented by at least the content indent to be counted as
    /// part of the list item.
    pub fn get_content_indent(&self) -> Option<usize> {
        self.content_indent.get()
    }

    pub fn set_content_indent(&self, content_indent: Option<usize>) {
        self.content_indent.set(content_indent);
    }
}
