use crate::{Arena, parser::SourceLine};

use super::BlockParser;

/// State of the parser that is used in block parsers.
///
/// *This interface is not intended to be implemented by clients.*
pub trait ParserState<'a> {
    /// The arena to create nodes in.
    fn arena(&self) -> &'a Arena<'a>;

    /// The current source line being parsed (full line)
    fn get_line(&self) -> SourceLine<'a>;

    /// The current index within the line (0-based)
    fn get_index(&self) -> usize;

    /// The index of the next non-space character starting from [`Self::get_index`] (may be the same) (0-based)
    fn get_next_non_space_index(&self) -> usize;

    /// The column is the position within the line after tab characters have been processed as 4-space tab stops.
    /// If the line is ASCII and doesn't contain any tabs, it's the same as the [`Self::get_index`]. If the line starts
    /// with a tab, followed by text, then the column for the first character of the text is 4 (the index is 1).
    ///
    /// Returns the current column within the line (0-based).
    fn get_column(&self) -> usize;

    /// The indentation in columns (either by spaces or tab stop of 4), starting from [`Self::get_column`]
    fn get_indent(&self) -> usize;

    /// Whether the current line is blank starting from the index
    fn is_blank(&self) -> bool;

    /// The deepest open block parser
    fn get_active_block_parser(&self) -> &dyn BlockParser<'a>;
}
