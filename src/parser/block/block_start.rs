use std::rc::Rc;

use crate::internal::block_start_impl::BlockStartImpl;

use super::BlockParser;

/// Result object for starting parsing of a block, see static methods for constructors.
pub struct BlockStart<'a>(pub(crate) BlockStartImpl<'a>);

impl<'a> BlockStart<'a> {
    /// Result for when there is no block start.
    pub fn none() -> Option<Self> {
        None
    }

    /// Start block(s) with the specified parser(s).
    pub fn of(block_parsers: Vec<Rc<dyn BlockParser<'a> + 'a>>) -> Self {
        Self(BlockStartImpl::new(block_parsers))
    }

    /// Continue parsing at the specified index, see [`ParserState::get_index`](super::ParserState::get_index).
    #[must_use]
    pub fn at_index(self, new_index: usize) -> Self {
        Self(self.0.at_index(new_index))
    }

    /// Continue parsing at the specified column (for tab handling), see
    /// [`ParserState::get_column`](super::ParserState::get_column).
    #[must_use]
    pub fn at_column(self, new_column: usize) -> Self {
        Self(self.0.at_column(new_column))
    }

    #[deprecated(
        note = "use `replace_paragraph_lines` instead; please raise an issue if that doesn't work for you for some reason"
    )]
    #[must_use]
    pub fn replace_active_block_parser(self) -> Self {
        Self(self.0.replace_active_block_parser())
    }

    /// Replace a number of lines from the current paragraph (as returned by
    /// [`MatchedBlockParser::get_paragraph_lines`](super::MatchedBlockParser::get_paragraph_lines)) with the new block.
    ///
    /// This is useful for parsing blocks that start with normal paragraphs and only have special marker syntax in later
    /// lines, e.g. in this:
    ///
    /// ```markdown
    /// Foo
    /// ===
    /// ```
    ///
    /// The `Foo` line is initially parsed as a normal paragraph, then `===` is parsed as a heading marker, replacing the
    /// 1 paragraph line before. The end result is a single Heading block.
    ///
    /// Note that source spans from the replaced lines are automatically added to the new block.
    ///
    /// `lines` is the number of lines to replace; use [`usize::MAX`] to replace the whole paragraph.
    ///
    /// # Panics
    ///
    /// If `lines` is 0.
    #[must_use]
    pub fn replace_paragraph_lines(self, lines: usize) -> Self {
        Self(self.0.replace_paragraph_lines(lines))
    }
}
