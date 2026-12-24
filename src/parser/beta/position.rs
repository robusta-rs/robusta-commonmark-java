/// Position within a [`Scanner`](super::Scanner). This is intentionally kept opaque so as not to expose the internal
/// structure of the Scanner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Position {
    pub(super) line_index: usize,
    pub(super) index: usize,
}

impl Position {
    pub(super) fn new(line_index: usize, index: usize) -> Self {
        Self { line_index, index }
    }
}
