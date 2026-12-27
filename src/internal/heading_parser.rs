use std::rc::Rc;

use crate::{
    Arena,
    node::{Heading, Node},
    parser::{
        InlineParser, SourceLine, SourceLines,
        beta::Scanner,
        block::{
            AbstractBlockParser, BlockContinue, BlockParserFactory, BlockStart, MatchedBlockParser,
            ParserState,
        },
    },
    text::Characters,
};

use super::util::parsing::Parsing;

pub struct HeadingParser<'a> {
    block: &'a Node<'a>,
    content: SourceLines<'a>,
}

impl<'a> HeadingParser<'a> {
    fn new(arena: &'a Arena<'a>, level: usize, content: SourceLines<'a>) -> Self {
        let block = Heading::default();
        block.set_level(level);
        Self { block: arena.alloc(block), content }
    }
}

impl<'a> AbstractBlockParser<'a> for HeadingParser<'a> {
    fn get_block(&self) -> &'a Node<'a> {
        self.block
    }

    fn try_continue(&self, _parser_state: &dyn ParserState<'a>) -> Option<BlockContinue> {
        // In both ATX and Setext headings, once we have the heading markup, there's nothing more to parse.
        BlockContinue::none()
    }

    fn parse_inlines(&self, inline_parser: &mut dyn InlineParser<'a>) {
        inline_parser.parse(self.content.clone(), self.block);
    }
}

pub struct Factory;

impl BlockParserFactory for Factory {
    fn try_start<'a>(
        &self,
        state: &dyn ParserState<'a>,
        matched_block_parser: &dyn MatchedBlockParser<'a>,
    ) -> Option<BlockStart<'a>> {
        if state.get_indent() >= Parsing::CODE_BLOCK_INDENT {
            return BlockStart::none();
        }

        let line = state.get_line();
        let content = line.get_content();
        let next_non_space = state.get_next_non_space_index();
        if content.as_bytes()[next_non_space] == b'#' {
            let atx_heading = HeadingParser::get_atx_heading(
                state.arena(),
                line.substring(next_non_space, content.len()),
            );
            if let Some(atx_heading) = atx_heading {
                return Some(BlockStart::of(vec![Rc::new(atx_heading)]).at_index(content.len()));
            }
        }

        if let Some(setext_heading_level) =
            HeadingParser::get_setext_heading_level(content, next_non_space)
        {
            let paragraph = matched_block_parser.get_paragraph_lines();
            if !paragraph.is_empty() {
                let paragraph_lines = paragraph.get_lines().len();
                let setext_heading =
                    HeadingParser::new(state.arena(), setext_heading_level, paragraph.clone());
                return Some(
                    BlockStart::of(vec![Rc::new(setext_heading)])
                        .at_index(content.len())
                        .replace_paragraph_lines(paragraph_lines),
                );
            }
        }

        BlockStart::none()
    }
}

impl<'a> HeadingParser<'a> {
    // spec: An ATX heading consists of a string of characters, parsed as inline content, between an opening sequence of
    // 1-6 unescaped # characters and an optional closing sequence of any number of unescaped # characters. The opening
    // sequence of # characters must be followed by a space or by the end of line. The optional closing sequence of #s
    // must be preceded by a space and may be followed by spaces only.
    fn get_atx_heading(arena: &'a Arena<'a>, line: SourceLine<'a>) -> Option<Self> {
        let mut scanner = Scanner::of(SourceLines::of(line));
        let level = scanner.match_multiple('#');

        if level == 0 || level > 6 {
            return None;
        }

        if !scanner.has_next() {
            // End of line after markers is an empty heading
            return Some(Self::new(arena, level, SourceLines::empty()));
        }

        let next = scanner.peek();
        if !(next == ' ' || next == '\t') {
            return None;
        }

        scanner.whitespace();
        let start = scanner.position();
        let mut end = start;
        let mut hash_can_end = true;

        while scanner.has_next() {
            match scanner.peek() {
                '#' => {
                    if hash_can_end {
                        scanner.match_multiple('#');
                        let whitespace = scanner.whitespace();
                        // If there's other characters, the hashes and spaces were part of the heading
                        if scanner.has_next() {
                            end = scanner.position();
                        }
                        hash_can_end = whitespace > 0;
                    } else {
                        scanner.next();
                        end = scanner.position();
                    }
                }
                ' ' | '\t' => {
                    hash_can_end = true;
                    scanner.next();
                }
                _ => {
                    hash_can_end = false;
                    scanner.next();
                    end = scanner.position();
                }
            }
        }

        let source = scanner.get_source(start, end);
        if source.get_content().is_empty() {
            return Some(Self::new(arena, level, SourceLines::empty()));
        }
        Some(Self::new(arena, level, source))
    }

    // spec: A setext heading underline is a sequence of = characters or a sequence of - characters, with no more than
    // 3 spaces indentation and any number of trailing spaces.
    fn get_setext_heading_level(line: &str, index: usize) -> Option<usize> {
        match line.as_bytes()[index] {
            b'=' if Self::is_setext_heading_rest(line, index + 1, '=') => Some(1),
            b'-' if Self::is_setext_heading_rest(line, index + 1, '-') => Some(2),
            _ => None,
        }
    }

    fn is_setext_heading_rest(line: &str, index: usize, marker: char) -> bool {
        let after_marker = Characters::skip(marker, line, index, line.len());
        let after_space = Characters::skip_space_tab(line, after_marker, line.len());
        after_space >= line.len()
    }
}
