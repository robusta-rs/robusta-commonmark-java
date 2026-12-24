use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use crate::{
    Arena,
    node::{FencedCodeBlock, Node},
    parser::{
        SourceLine,
        block::{
            AbstractBlockParser, BlockContinue, BlockParserFactory, BlockStart, MatchedBlockParser,
            ParserState,
        },
    },
    text::Characters,
};

use super::util::{escaping::Escaping, parsing::Parsing};

pub struct FencedCodeBlockParser<'a> {
    arena: &'a Arena<'a>,
    block: &'a Node<'a>,
    fence_char: char,
    opening_fence_length: usize,

    first_line: Cell<Option<&'a str>>,
    other_lines: RefCell<String>,
}

impl<'a> FencedCodeBlockParser<'a> {
    fn new(
        arena: &'a Arena<'a>,
        fence_char: char,
        fence_length: usize,
        fence_indent: usize,
    ) -> Self {
        let block = FencedCodeBlock::default();
        block.set_fence_character(Some(if fence_char == '`' { "`" } else { "~" }));
        block.set_opening_fence_length(Some(fence_length));
        block.set_fence_indent(fence_indent);
        Self {
            arena,
            block: arena.alloc(block),
            fence_char,
            opening_fence_length: fence_length,
            first_line: Cell::new(None),
            other_lines: RefCell::default(),
        }
    }

    fn fenced_code_block(&self) -> &'a FencedCodeBlock<'a> {
        self.block.as_fenced_code_block().expect("created as a fenced code block")
    }
}

impl<'a> AbstractBlockParser<'a> for FencedCodeBlockParser<'a> {
    fn get_block(&self) -> &'a Node<'a> {
        self.block
    }

    fn try_continue(&self, state: &dyn ParserState<'a>) -> Option<BlockContinue> {
        let next_non_space = state.get_next_non_space_index();
        let mut new_index = state.get_index();
        let line = state.get_line().get_content();
        if state.get_indent() < Parsing::CODE_BLOCK_INDENT
            && next_non_space < line.len()
            && self.try_closing(line, next_non_space)
        {
            // closing fence - we're at end of line, so we can finalize now
            return BlockContinue::finished();
        }
        // skip optional spaces of fence indent
        let mut i = self.fenced_code_block().get_fence_indent();
        while i > 0 && line.as_bytes().get(new_index) == Some(&b' ') {
            new_index += 1;
            i -= 1;
        }
        BlockContinue::at_index(new_index)
    }

    fn add_line(&self, line: SourceLine<'a>) {
        if self.first_line.get().is_none() {
            self.first_line.set(Some(line.get_content()));
        } else {
            let mut other_lines = self.other_lines.borrow_mut();
            other_lines.push_str(line.get_content());
            other_lines.push('\n');
        }
    }

    fn close_block(&self) {
        // first line becomes info string
        let first_line = self.first_line.get().expect("the line of the opening fence is added");
        // Java's `trim` also removes control characters
        let info = first_line.trim_matches(|c| c <= ' ');
        self.fenced_code_block().set_info(self.arena.alloc_str(Escaping::unescape_string(info)));
        self.fenced_code_block().set_literal(self.arena.alloc_str(self.other_lines.take()));
    }
}

pub struct Factory;

impl BlockParserFactory for Factory {
    fn try_start<'a>(
        &self,
        state: &dyn ParserState<'a>,
        _matched_block_parser: &dyn MatchedBlockParser<'a>,
    ) -> Option<BlockStart<'a>> {
        let indent = state.get_indent();
        if indent >= Parsing::CODE_BLOCK_INDENT {
            return BlockStart::none();
        }

        let next_non_space = state.get_next_non_space_index();
        let block_parser = FencedCodeBlockParser::check_opener(
            state.arena(),
            state.get_line().get_content(),
            next_non_space,
            indent,
        )?;
        let new_index = next_non_space + block_parser.opening_fence_length;
        Some(BlockStart::of(vec![Rc::new(block_parser)]).at_index(new_index))
    }
}

impl<'a> FencedCodeBlockParser<'a> {
    // spec: A code fence is a sequence of at least three consecutive backtick characters (`) or tildes (~). (Tildes and
    // backticks cannot be mixed.)
    fn check_opener(arena: &'a Arena<'a>, line: &str, index: usize, indent: usize) -> Option<Self> {
        // The fence is only the run of the first character, the info string can start directly after it with the other
        // character (e.g. "```~" or "~~~`").
        let length = line.len();
        let backticks = Characters::skip('`', line, index, length) - index;
        let tildes = Characters::skip('~', line, index, length) - index;
        if backticks >= 3 {
            // spec: If the info string comes after a backtick fence, it may not contain any backtick characters.
            if Characters::find('`', line, index + backticks).is_some() {
                return None;
            }
            Some(Self::new(arena, '`', backticks, indent))
        } else if tildes >= 3 {
            // spec: Info strings for tilde code blocks can contain backticks and tildes
            Some(Self::new(arena, '~', tildes, indent))
        } else {
            None
        }
    }

    // spec: The content of the code block consists of all subsequent lines, until a closing code fence of the same type
    // as the code block began with (backticks or tildes), and with at least as many backticks or tildes as the opening
    // code fence.
    fn try_closing(&self, line: &str, index: usize) -> bool {
        let fences = Characters::skip(self.fence_char, line, index, line.len()) - index;
        if fences < self.opening_fence_length {
            return false;
        }
        // spec: The closing code fence [...] may be followed only by spaces, which are ignored.
        let after = Characters::skip_space_tab(line, index + fences, line.len());
        if after == line.len() {
            self.fenced_code_block().set_closing_fence_length(Some(fences));
            return true;
        }
        false
    }
}
