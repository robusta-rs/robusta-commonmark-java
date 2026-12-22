use crate::internal::block_continue_impl::BlockContinueImpl;

/// Result object for continuing parsing of a block, see static methods for constructors.
pub struct BlockContinue(pub(crate) BlockContinueImpl);

impl BlockContinue {
    pub fn none() -> Option<Self> {
        None
    }

    pub fn at_index(new_index: usize) -> Option<Self> {
        Some(Self(BlockContinueImpl::new(Some(new_index), None, false)))
    }

    pub fn at_column(new_column: usize) -> Option<Self> {
        Some(Self(BlockContinueImpl::new(None, Some(new_column), false)))
    }

    pub fn finished() -> Option<Self> {
        Some(Self(BlockContinueImpl::new(None, None, true)))
    }
}
