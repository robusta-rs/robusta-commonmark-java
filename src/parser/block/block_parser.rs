use crate::{
    internal::{list_block_parser::ListBlockParser, paragraph_parser::ParagraphParser},
    node::{DefinitionMap, Node, SourceSpan},
    parser::{InlineParser, SourceLine},
};

use super::{BlockContinue, ParserState};

/// Parser for a specific block node.
///
/// Implementations should implement [`AbstractBlockParser`](super::AbstractBlockParser) instead of this directly. The
/// parser of an open block is shared, so a parser keeps what it changes in cells.
pub trait BlockParser<'a> {
    /// Return true if the block that is parsed is a container (contains other blocks), or false if it's a leaf.
    fn is_container(&self) -> bool;

    /// Return true if the block can have lazy continuation lines.
    ///
    /// Lazy continuation lines are lines that were rejected by this [`Self::try_continue`] but didn't match any other
    /// block parsers either.
    ///
    /// If true is returned here, those lines will get added via [`Self::add_line`]. For false, the block is closed
    /// instead.
    fn can_have_lazy_continuation_lines(&self) -> bool;

    fn can_contain(&self, child_block: &'a Node<'a>) -> bool;

    fn get_block(&self) -> &'a Node<'a>;

    fn try_continue(&self, parser_state: &dyn ParserState<'a>) -> Option<BlockContinue>;

    /// Add the part of a line that belongs to this block parser to parse (i.e. without any container block markers).
    /// Note that the line will only include a [`SourceLine::get_source_span`] if source spans are enabled for inlines.
    fn add_line(&self, line: SourceLine<'a>);

    /// Add a source span of the currently parsed block. The default implementation in
    /// [`AbstractBlockParser`](super::AbstractBlockParser) adds it to the block. Unless you have some complicated
    /// parsing where you need to check source positions, you don't need to override this.
    fn add_source_span(&self, source_span: SourceSpan);

    /// Return definitions parsed by this parser. The definitions returned here can later be accessed during inline
    /// parsing via [`InlineParserContext::get_definition`](crate::parser::InlineParserContext::get_definition).
    fn get_definitions(&self) -> Vec<DefinitionMap<'a>>;

    fn close_block(&self);

    fn parse_inlines(&self, inline_parser: &mut dyn InlineParser<'a>);

    #[doc(hidden)]
    fn as_list_block_parser(&self) -> Option<&ListBlockParser<'a>> {
        None
    }

    #[doc(hidden)]
    fn as_paragraph_parser(&self) -> Option<&ParagraphParser<'a>> {
        None
    }
}
