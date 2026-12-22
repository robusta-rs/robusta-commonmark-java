use std::{cell::RefCell, rc::Rc};

use crate::{
    Arena,
    node::{IndentedCodeBlock, Node},
    parser::{
        SourceLine,
        block::{
            AbstractBlockParser, BlockContinue, BlockParserFactory, BlockStart, MatchedBlockParser,
            ParserState,
        },
    },
    text::Characters,
};

use super::util::parsing::Parsing;

pub struct IndentedCodeBlockParser<'a> {
    arena: &'a Arena<'a>,
    block: &'a Node<'a>,
    lines: RefCell<Vec<&'a str>>,
}

impl<'a> IndentedCodeBlockParser<'a> {
    fn new(arena: &'a Arena<'a>) -> Self {
        Self { arena, block: arena.alloc(IndentedCodeBlock::default()), lines: RefCell::default() }
    }
}

impl<'a> AbstractBlockParser<'a> for IndentedCodeBlockParser<'a> {
    fn get_block(&self) -> &'a Node<'a> {
        self.block
    }

    fn try_continue(&self, state: &dyn ParserState<'a>) -> Option<BlockContinue> {
        if state.get_indent() >= Parsing::CODE_BLOCK_INDENT {
            BlockContinue::at_column(state.get_column() + Parsing::CODE_BLOCK_INDENT)
        } else if state.is_blank() {
            BlockContinue::at_index(state.get_next_non_space_index())
        } else {
            BlockContinue::none()
        }
    }

    fn add_line(&self, line: SourceLine<'a>) {
        self.lines.borrow_mut().push(line.get_content());
    }

    fn close_block(&self) {
        let lines = self.lines.borrow();
        let end =
            lines.iter().rposition(|line| !Characters::is_blank(line)).map_or(0, |last| last + 1);

        let mut sb = String::new();
        for line in &lines[..end] {
            sb.push_str(line);
            sb.push('\n');
        }

        let block = self.block.as_indented_code_block().expect("created as an indented code block");
        block.set_literal(self.arena.alloc_str(sb));
    }
}

pub struct Factory;

impl BlockParserFactory for Factory {
    fn try_start<'a>(
        &self,
        state: &dyn ParserState<'a>,
        _matched_block_parser: &dyn MatchedBlockParser<'a>,
    ) -> Option<BlockStart<'a>> {
        // An indented code block cannot interrupt a paragraph.
        if state.get_indent() >= Parsing::CODE_BLOCK_INDENT
            && !state.is_blank()
            && state.get_active_block_parser().get_block().as_paragraph().is_none()
        {
            let block_parser = IndentedCodeBlockParser::new(state.arena());
            let new_column = state.get_column() + Parsing::CODE_BLOCK_INDENT;
            Some(BlockStart::of(vec![Rc::new(block_parser)]).at_column(new_column))
        } else {
            BlockStart::none()
        }
    }
}
