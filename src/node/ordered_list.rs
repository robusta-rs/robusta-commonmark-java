use std::cell::Cell;

use crate::Arena;

use super::{ListBlock, Node, Visitor};

/// An ordered list, e.g.:
///
/// ```markdown
/// 1. One
/// 2. Two
/// 3. Three
/// ```
///
/// The children are [`ListItem`](crate::node::ListItem) blocks, which contain other blocks (or nested lists).
///
/// See <https://spec.commonmark.org/0.31.2/#list-items>.
#[derive(Default)]
pub struct OrderedList<'a> {
    pub list_block: ListBlock,
    marker_delimiter: Cell<Option<&'a str>>,
    marker_start_number: Cell<Option<usize>>,
}

impl<'a> OrderedList<'a> {
    pub(crate) fn accept<V: Visitor<'a> + ?Sized>(&'a self, node: &'a Node<'a>, visitor: &mut V) {
        visitor.visit_ordered_list(node, self);
    }

    /// The start number used in the marker, e.g. `1`, if available.
    pub fn get_marker_start_number(&self) -> Option<usize> {
        self.marker_start_number.get()
    }

    pub fn set_marker_start_number(&self, marker_start_number: Option<usize>) {
        self.marker_start_number.set(marker_start_number);
    }

    /// The delimiter used in the marker, e.g. `.` or `)`, if available.
    pub fn get_marker_delimiter(&self) -> Option<&'a str> {
        self.marker_delimiter.get()
    }

    pub fn set_marker_delimiter(&self, marker_delimiter: Option<&'a str>) {
        self.marker_delimiter.set(marker_delimiter);
    }

    #[deprecated(note = "use `get_marker_start_number` instead")]
    pub fn get_start_number(&self) -> usize {
        self.marker_start_number.get().unwrap_or(0)
    }

    #[deprecated(note = "use `set_marker_start_number` instead")]
    pub fn set_start_number(&self, start_number: usize) {
        self.marker_start_number.set((start_number != 0).then_some(start_number));
    }

    #[deprecated(note = "use `get_marker_delimiter` instead")]
    pub fn get_delimiter(&self) -> char {
        self.marker_delimiter.get().and_then(|delimiter| delimiter.chars().next()).unwrap_or('\0')
    }

    #[deprecated(note = "use `set_marker_delimiter` instead")]
    pub fn set_delimiter(&self, arena: &'a Arena<'a>, delimiter: char) {
        self.marker_delimiter
            .set((delimiter != '\0').then(|| arena.alloc_str(delimiter.to_string())));
    }
}
