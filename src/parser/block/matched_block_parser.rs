use crate::parser::SourceLines;

use super::BlockParser;

/// Open block parser that was last matched during the continue phase. This is different from the currently active
/// block parser, as an unmatched block is only closed when a new block is started.
///
/// *This interface is not intended to be implemented by clients.*
pub trait MatchedBlockParser<'a> {
    fn get_matched_block_parser(&self) -> &dyn BlockParser<'a>;

    /// Returns the current paragraph lines if the matched block is a paragraph, or an empty list.
    fn get_paragraph_lines(&self) -> SourceLines<'a>;
}
