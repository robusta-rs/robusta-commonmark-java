use std::cell::Cell;

use crate::Arena;

use super::{ListBlock, Node, Visitor};

/// A bullet list, e.g.:
///
/// ```markdown
/// - One
/// - Two
/// - Three
/// ```
///
/// The children are [`ListItem`](crate::node::ListItem) blocks, which contain other blocks (or nested lists).
///
/// See <https://spec.commonmark.org/0.31.2/#list-items>.
#[derive(Default)]
pub struct BulletList<'a> {
    pub list_block: ListBlock,
    marker: Cell<Option<&'a str>>,
}

impl<'a> BulletList<'a> {
    pub(crate) fn accept<V: Visitor<'a> + ?Sized>(&'a self, node: &'a Node<'a>, visitor: &mut V) {
        visitor.visit_bullet_list(node, self);
    }

    /// The bullet list marker that was used, e.g. `-`, `*` or `+`, if available.
    pub fn get_marker(&self) -> Option<&'a str> {
        self.marker.get()
    }

    pub fn set_marker(&self, marker: Option<&'a str>) {
        self.marker.set(marker);
    }

    #[deprecated(note = "use `get_marker` instead")]
    pub fn get_bullet_marker(&self) -> char {
        self.marker.get().and_then(|marker| marker.chars().next()).unwrap_or('\0')
    }

    #[deprecated(note = "use `set_marker` instead")]
    pub fn set_bullet_marker(&self, arena: &'a Arena<'a>, bullet_marker: char) {
        self.marker
            .set((bullet_marker != '\0').then(|| arena.alloc_str(bullet_marker.to_string())));
    }
}
