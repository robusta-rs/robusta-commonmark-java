use std::rc::Rc;

use crate::{
    Arena,
    node::{Node, ThematicBreak},
    parser::block::{
        AbstractBlockParser, BlockContinue, BlockParserFactory, BlockStart, MatchedBlockParser,
        ParserState,
    },
};

pub struct ThematicBreakParser<'a> {
    block: &'a Node<'a>,
}

impl<'a> ThematicBreakParser<'a> {
    fn new(arena: &'a Arena<'a>, literal: &'a str) -> Self {
        let block = ThematicBreak::default();
        block.set_literal(Some(literal));
        Self { block: arena.alloc(block) }
    }
}

impl<'a> AbstractBlockParser<'a> for ThematicBreakParser<'a> {
    fn get_block(&self) -> &'a Node<'a> {
        self.block
    }

    fn try_continue(&self, _state: &dyn ParserState<'a>) -> Option<BlockContinue> {
        // a horizontal rule can never container > 1 line, so fail to match
        BlockContinue::none()
    }
}

pub struct Factory;

impl BlockParserFactory for Factory {
    fn try_start<'a>(
        &self,
        state: &dyn ParserState<'a>,
        _matched_block_parser: &dyn MatchedBlockParser<'a>,
    ) -> Option<BlockStart<'a>> {
        if state.get_indent() >= 4 {
            return BlockStart::none();
        }
        let next_non_space = state.get_next_non_space_index();
        let line = state.get_line().get_content();
        if ThematicBreakParser::is_thematic_break(line, next_non_space) {
            let literal = &line[state.get_index()..];
            let block_parser = ThematicBreakParser::new(state.arena(), literal);
            Some(BlockStart::of(vec![Rc::new(block_parser)]).at_index(line.len()))
        } else {
            BlockStart::none()
        }
    }
}

impl ThematicBreakParser<'_> {
    // spec: A line consisting of 0-3 spaces of indentation, followed by a sequence of three or more matching -, _, or *
    // characters, each followed optionally by any number of spaces, forms a thematic break.
    fn is_thematic_break(line: &str, index: usize) -> bool {
        let mut dashes = 0;
        let mut underscores = 0;
        let mut asterisks = 0;
        for b in &line.as_bytes()[index..] {
            match b {
                b'-' => dashes += 1,
                b'_' => underscores += 1,
                b'*' => asterisks += 1,
                // Allowed, even between markers
                b' ' | b'\t' => {}
                _ => return false,
            }
        }

        (dashes >= 3 && underscores == 0 && asterisks == 0)
            || (underscores >= 3 && dashes == 0 && asterisks == 0)
            || (asterisks >= 3 && dashes == 0 && underscores == 0)
    }
}
