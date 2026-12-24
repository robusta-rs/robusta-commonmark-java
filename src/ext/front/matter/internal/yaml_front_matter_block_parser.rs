use std::{
    cell::RefCell,
    rc::Rc,
    sync::{Arc, LazyLock},
};

use regex::Regex;

use crate::{
    Arena,
    ext::front::matter::{
        YamlFrontMatterBlock,
        parser::{FrontMatterParser, FrontMatterParserFactory, SeparatorRole},
    },
    node::{Node, NodeData},
    parser::block::{
        AbstractBlockParser, BlockContinue, BlockParserFactory, BlockStart, MatchedBlockParser,
        ParserState,
    },
};

// `\s` and `.` as Java matches them: `\s` is ASCII, and `.` is no line terminator
pub const S: &str = r"[ \t\n\x0B\x0C\r]";
pub const DOT: &str = r"[^\n\r\x{85}\x{2028}\x{2029}]";

static REGEX_BEGIN: LazyLock<Regex> = LazyLock::new(|| regex(&format!("^-{{3}}({S}{DOT}*)?$")));
static REGEX_END: LazyLock<Regex> =
    LazyLock::new(|| regex(&format!(r"^(-{{3}}|\.{{3}})({S}{DOT}*)?$")));

pub fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).expect("valid pattern")
}

pub struct YamlFrontMatterBlockParser<'a> {
    arena: &'a Arena<'a>,
    block: &'a Node<'a>,
    front_matter_parser: RefCell<Box<dyn FrontMatterParser>>,
}

impl<'a> YamlFrontMatterBlockParser<'a> {
    fn new(arena: &'a Arena<'a>, front_matter_parser: Box<dyn FrontMatterParser>) -> Self {
        Self {
            arena,
            block: arena.alloc(NodeData::CustomBlock(Box::new(YamlFrontMatterBlock))),
            front_matter_parser: RefCell::new(front_matter_parser),
        }
    }
}

impl<'a> AbstractBlockParser<'a> for YamlFrontMatterBlockParser<'a> {
    fn get_block(&self) -> &'a Node<'a> {
        self.block
    }

    fn try_continue(&self, parser_state: &dyn ParserState<'a>) -> Option<BlockContinue> {
        let line = parser_state.get_line();
        let mut front_matter_parser = self.front_matter_parser.borrow_mut();

        if REGEX_END.is_match(line.get_content()) {
            return match front_matter_parser.on_ending_separator(self.arena, self.block, line) {
                SeparatorRole::BlockEnd => BlockContinue::finished(),
                SeparatorRole::Content => BlockContinue::at_index(parser_state.get_index()),
            };
        }

        front_matter_parser.on_next_line(self.arena, self.block, line);
        BlockContinue::at_index(parser_state.get_index())
    }
}

pub struct Factory {
    front_matter_parser_factory: Arc<dyn FrontMatterParserFactory>,
}

impl Factory {
    pub fn new(factory: Arc<dyn FrontMatterParserFactory>) -> Self {
        Self { front_matter_parser_factory: factory }
    }
}

impl BlockParserFactory for Factory {
    fn try_start<'a>(
        &self,
        state: &dyn ParserState<'a>,
        matched_block_parser: &dyn MatchedBlockParser<'a>,
    ) -> Option<BlockStart<'a>> {
        let line = state.get_line().get_content();
        let parent = matched_block_parser.get_matched_block_parser().get_block();
        // check whether this line is the first line of whole document or not
        if parent.as_document().is_some()
            && parent.get_first_child().is_none()
            && REGEX_BEGIN.is_match(line)
        {
            let block_parser = YamlFrontMatterBlockParser::new(
                state.arena(),
                self.front_matter_parser_factory.create(),
            );
            return Some(
                BlockStart::of(vec![Rc::new(block_parser)])
                    .at_index(state.get_next_non_space_index()),
            );
        }

        BlockStart::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regexes_match_as_in_java() {
        assert!(REGEX_BEGIN.is_match("---\u{B}foo"));
        assert!(!REGEX_BEGIN.is_match("---\u{A0}foo"));
        for line_terminator in ['\n', '\r', '\u{85}', '\u{2028}', '\u{2029}'] {
            assert!(!REGEX_BEGIN.is_match(&format!("--- foo{line_terminator}")));
            assert!(!REGEX_END.is_match(&format!("... foo{line_terminator}")));
        }
    }
}
