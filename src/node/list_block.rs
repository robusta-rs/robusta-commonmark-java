use std::cell::Cell;

/// What a [`BulletList`](crate::node::BulletList) and an [`OrderedList`](crate::node::OrderedList) have in common.
#[derive(Default)]
pub struct ListBlock {
    tight: Cell<bool>,
}

impl ListBlock {
    /// Whether this list is tight or loose, see <https://spec.commonmark.org/0.31.2/#tight>.
    pub fn is_tight(&self) -> bool {
        self.tight.get()
    }

    pub fn set_tight(&self, tight: bool) {
        self.tight.set(tight);
    }
}
