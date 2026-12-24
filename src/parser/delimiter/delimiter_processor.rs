use std::any::Any;

use crate::Arena;

use super::DelimiterRun;

/// Custom delimiter processor for additional delimiters besides `_` and `*`.
///
/// Note that the same instance may be used by multiple parsers.
///
/// See also [`InlineContentParserFactory`](crate::parser::beta::InlineContentParserFactory).
pub trait DelimiterProcessor: Any + Send + Sync {
    /// The character that marks the beginning of a delimited node, must not clash with any built-in special characters.
    fn get_opening_character(&self) -> char;

    /// The character that marks the the ending of a delimited node, must not clash with any built-in special characters.
    /// Note that for a symmetric delimiter such as "*", this is the same as the opening.
    fn get_closing_character(&self) -> char;

    /// Minimum number of delimiter characters that are needed to activate this. Must be at least 1.
    fn get_min_length(&self) -> usize;

    /// Process the delimiter runs.
    ///
    /// The processor can examine the runs and the nodes and decide if it wants to process or not. If not, it should not
    /// change any nodes and return 0. If yes, it should do the processing (wrapping nodes, etc) and then return how many
    /// delimiters were used, which must not be greater than the length of either opener or closer.
    ///
    /// Note that removal (unlinking) of the used delimiter [`Text`](crate::node::Text) nodes is done by the caller.
    fn process<'a>(
        &self,
        arena: &'a Arena<'a>,
        opening_run: &dyn DelimiterRun<'a>,
        closing_run: &dyn DelimiterRun<'a>,
    ) -> usize;
}
