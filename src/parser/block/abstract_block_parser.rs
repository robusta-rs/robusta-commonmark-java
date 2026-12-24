use crate::{
    internal::{list_block_parser::ListBlockParser, paragraph_parser::ParagraphParser},
    node::{DefinitionMap, Node, SourceSpan},
    parser::{InlineParser, SourceLine},
};

use super::{BlockContinue, BlockParser, ParserState};

/// Block parser with defaults for a leaf block that ignores its lines.
pub trait AbstractBlockParser<'a> {
    fn is_container(&self) -> bool {
        false
    }

    fn can_have_lazy_continuation_lines(&self) -> bool {
        false
    }

    fn can_contain(&self, _child_block: &'a Node<'a>) -> bool {
        false
    }

    /// See [`BlockParser::get_block`].
    fn get_block(&self) -> &'a Node<'a>;

    /// See [`BlockParser::try_continue`].
    fn try_continue(&self, parser_state: &dyn ParserState<'a>) -> Option<BlockContinue>;

    fn add_line(&self, _line: SourceLine<'a>) {}

    fn add_source_span(&self, source_span: SourceSpan) {
        self.get_block().add_source_span(source_span);
    }

    /// See [`BlockParser::get_definitions`].
    fn get_definitions(&self) -> Vec<DefinitionMap<'a>> {
        Vec::new()
    }

    fn close_block(&self) {}

    fn parse_inlines(&self, _inline_parser: &mut dyn InlineParser<'a>) {}

    #[doc(hidden)]
    fn as_list_block_parser(&self) -> Option<&ListBlockParser<'a>> {
        None
    }

    #[doc(hidden)]
    fn as_paragraph_parser(&self) -> Option<&ParagraphParser<'a>> {
        None
    }
}

impl<'a, P: AbstractBlockParser<'a>> BlockParser<'a> for P {
    fn is_container(&self) -> bool {
        AbstractBlockParser::is_container(self)
    }

    fn can_have_lazy_continuation_lines(&self) -> bool {
        AbstractBlockParser::can_have_lazy_continuation_lines(self)
    }

    fn can_contain(&self, child_block: &'a Node<'a>) -> bool {
        AbstractBlockParser::can_contain(self, child_block)
    }

    fn get_block(&self) -> &'a Node<'a> {
        AbstractBlockParser::get_block(self)
    }

    fn try_continue(&self, parser_state: &dyn ParserState<'a>) -> Option<BlockContinue> {
        AbstractBlockParser::try_continue(self, parser_state)
    }

    fn add_line(&self, line: SourceLine<'a>) {
        AbstractBlockParser::add_line(self, line);
    }

    fn add_source_span(&self, source_span: SourceSpan) {
        AbstractBlockParser::add_source_span(self, source_span);
    }

    fn get_definitions(&self) -> Vec<DefinitionMap<'a>> {
        AbstractBlockParser::get_definitions(self)
    }

    fn close_block(&self) {
        AbstractBlockParser::close_block(self);
    }

    fn parse_inlines(&self, inline_parser: &mut dyn InlineParser<'a>) {
        AbstractBlockParser::parse_inlines(self, inline_parser);
    }

    fn as_list_block_parser(&self) -> Option<&ListBlockParser<'a>> {
        AbstractBlockParser::as_list_block_parser(self)
    }

    fn as_paragraph_parser(&self) -> Option<&ParagraphParser<'a>> {
        AbstractBlockParser::as_paragraph_parser(self)
    }
}
