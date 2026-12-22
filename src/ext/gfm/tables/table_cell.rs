use std::cell::Cell;

use crate::node::CustomNode;

/// Table cell of a [`TableRow`](super::TableRow) containing inline nodes.
#[derive(Default)]
pub struct TableCell {
    header: Cell<bool>,
    alignment: Cell<Option<Alignment>>,
    width: Cell<usize>,
}

impl CustomNode for TableCell {}

impl TableCell {
    /// Whether the cell is a header or not.
    pub fn is_header(&self) -> bool {
        self.header.get()
    }

    pub fn set_header(&self, header: bool) {
        self.header.set(header);
    }

    /// The cell alignment or `None` if no specific alignment.
    pub fn get_alignment(&self) -> Option<Alignment> {
        self.alignment.get()
    }

    pub fn set_alignment(&self, alignment: Option<Alignment>) {
        self.alignment.set(alignment);
    }

    /// The cell width (the number of dash and colon characters in the delimiter row of the table for this column).
    pub fn get_width(&self) -> usize {
        self.width.get()
    }

    pub fn set_width(&self, width: usize) {
        self.width.set(width);
    }
}

/// How the cell is aligned horizontally.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alignment {
    Left,
    Center,
    Right,
}
