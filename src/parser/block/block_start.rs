use std::rc::Rc;

use crate::internal::block_start_impl::BlockStartImpl;

use super::BlockParser;

/// Result object for starting parsing of a block, see static methods for constructors.
pub struct BlockStart<'a>(pub(crate) BlockStartImpl<'a>);

impl<'a> BlockStart<'a> {
    pub fn none() -> Option<Self> {
        None
    }

    pub fn of(block_parsers: Vec<Rc<dyn BlockParser<'a> + 'a>>) -> Self {
        Self(BlockStartImpl::new(block_parsers))
    }

    #[must_use]
    pub fn at_index(self, new_index: usize) -> Self {
        Self(self.0.at_index(new_index))
    }

    #[must_use]
    pub fn at_column(self, new_column: usize) -> Self {
        Self(self.0.at_column(new_column))
    }

    #[must_use]
    pub fn replace_active_block_parser(self) -> Self {
        Self(self.0.replace_active_block_parser())
    }
}
