use std::cell::Cell;

use super::{Node, Visitor};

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
