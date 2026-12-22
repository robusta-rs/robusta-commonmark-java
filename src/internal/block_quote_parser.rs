use std::rc::Rc;

use crate::{
    Arena,
    node::{BlockQuote, Node},
    parser::block::{
        AbstractBlockParser, BlockContinue, BlockParserFactory, BlockStart, MatchedBlockParser,
        ParserState,
    },
    text::Characters,
};

use super::util::parsing::Parsing;

pub struct BlockQuoteParser<'a> {
    block: &'a Node<'a>,
}

impl<'a> AbstractBlockParser<'a> for BlockQuoteParser<'a> {
    fn is_container(&self) -> bool {
        true
    }

    fn can_contain(&self, _block: &'a Node<'a>) -> bool {
        true
    }

    fn get_block(&self) -> &'a Node<'a> {
        self.block
    }

    fn try_continue(&self, state: &dyn ParserState<'a>) -> Option<BlockContinue> {
        let next_non_space = state.get_next_non_space_index();
        if Self::is_marker(state, next_non_space) {
            let mut new_column = state.get_column() + state.get_indent() + 1;
            // optional following space or tab
            if Characters::is_space_or_tab(state.get_line().get_content(), next_non_space + 1) {
                new_column += 1;
            }
            BlockContinue::at_column(new_column)
        } else {
            BlockContinue::none()
        }
    }
}

impl<'a> BlockQuoteParser<'a> {
    fn new(arena: &'a Arena<'a>) -> Self {
        Self { block: arena.alloc(BlockQuote) }
    }

    fn is_marker(state: &dyn ParserState<'a>, index: usize) -> bool {
        let line = state.get_line().get_content();
        state.get_indent() < Parsing::CODE_BLOCK_INDENT && line.as_bytes().get(index) == Some(&b'>')
    }
}

pub struct Factory;

impl BlockParserFactory for Factory {
    fn try_start<'a>(
        &self,
        state: &dyn ParserState<'a>,
        _matched_block_parser: &dyn MatchedBlockParser<'a>,
    ) -> Option<BlockStart<'a>> {
        let next_non_space = state.get_next_non_space_index();
        if BlockQuoteParser::is_marker(state, next_non_space) {
            let mut new_column = state.get_column() + state.get_indent() + 1;
            // optional following space or tab
            if Characters::is_space_or_tab(state.get_line().get_content(), next_non_space + 1) {
                new_column += 1;
            }
            Some(
                BlockStart::of(vec![Rc::new(BlockQuoteParser::new(state.arena()))])
                    .at_column(new_column),
            )
        } else {
            BlockStart::none()
        }
    }
}
