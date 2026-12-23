use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::LazyLock,
};

use regex::Regex;

use crate::{
    Arena,
    ext::front::matter::{YamlFrontMatterBlock, YamlFrontMatterNode},
    node::{Node, NodeData},
    parser::{
        InlineParser, SourceLine,
        block::{
            AbstractBlockParser, BlockContinue, BlockParserFactory, BlockStart, MatchedBlockParser,
            ParserState,
        },
    },
};

// `\s` and `.` as Java matches them: `\s` is ASCII, and `.` is no line terminator
const S: &str = r"[ \t\n\x0B\x0C\r]";
const DOT: &str = r"[^\n\r\x{85}\x{2028}\x{2029}]";

static REGEX_METADATA: LazyLock<Regex> =
    LazyLock::new(|| regex(&format!("^[ ]{{0,3}}([A-Za-z0-9._-]+):{S}*({DOT}*)$")));
static REGEX_METADATA_LIST: LazyLock<Regex> =
    LazyLock::new(|| regex(&format!("^[ ]+-{S}*({DOT}*)$")));
static REGEX_METADATA_LITERAL: LazyLock<Regex> =
    LazyLock::new(|| regex(&format!("^{S}*({DOT}*)$")));
static REGEX_BEGIN: LazyLock<Regex> = LazyLock::new(|| regex(&format!("^-{{3}}({S}{DOT}*)?$")));
static REGEX_END: LazyLock<Regex> =
    LazyLock::new(|| regex(&format!(r"^(-{{3}}|\.{{3}})({S}{DOT}*)?$")));

fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).expect("valid pattern")
}

pub struct YamlFrontMatterBlockParser<'a> {
    arena: &'a Arena<'a>,
    in_literal: Cell<bool>,
    current_key: RefCell<Option<String>>,
    current_values: RefCell<Vec<String>>,
    block: &'a Node<'a>,
}

impl<'a> YamlFrontMatterBlockParser<'a> {
    fn new(arena: &'a Arena<'a>) -> Self {
        Self {
            arena,
            in_literal: Cell::new(false),
            current_key: RefCell::new(None),
            current_values: RefCell::new(Vec::new()),
            block: arena.alloc(NodeData::CustomBlock(Box::new(YamlFrontMatterBlock))),
        }
    }
}

impl<'a> AbstractBlockParser<'a> for YamlFrontMatterBlockParser<'a> {
    fn get_block(&self) -> &'a Node<'a> {
        self.block
    }

    fn add_line(&self, _line: SourceLine<'a>) {}

    fn try_continue(&self, parser_state: &dyn ParserState<'a>) -> Option<BlockContinue> {
        let line = parser_state.get_line().get_content();

        if REGEX_END.is_match(line) {
            self.append_current_node();
            return BlockContinue::finished();
        }

        if let Some(captures) = REGEX_METADATA.captures(line) {
            self.append_current_node();

            let (_, [key, value]) = captures.extract();
            self.in_literal.set(value == "|");
            self.current_key.replace(Some(key.to_string()));
            let mut values = Vec::new();
            if value != "|" && !value.is_empty() {
                values.push(Self::parse_string(value));
            }
            self.current_values.replace(values);
        } else if self.in_literal.get() {
            if let Some(captures) = REGEX_METADATA_LITERAL.captures(line) {
                let value = captures[1].trim_matches(|c| c <= ' ');
                let mut current_values = self.current_values.borrow_mut();
                if let [current_value] = current_values.as_mut_slice() {
                    current_value.push('\n');
                    current_value.push_str(value);
                } else {
                    current_values.push(value.to_string());
                }
            }
        } else if let Some(captures) = REGEX_METADATA_LIST.captures(line) {
            self.current_values.borrow_mut().push(Self::parse_string(&captures[1]));
        }

        BlockContinue::at_index(parser_state.get_index())
    }

    fn parse_inlines(&self, _inline_parser: &mut dyn InlineParser<'a>) {}
}

impl YamlFrontMatterBlockParser<'_> {
    /// What Java's `tryContinue` does at the end of the block and before each key.
    fn append_current_node(&self) {
        if let Some(key) = self.current_key.take() {
            let node = YamlFrontMatterNode::new(key, self.current_values.take());
            self.block.append_child(self.arena.alloc(NodeData::CustomNode(Box::new(node))));
        }
    }

    fn parse_string(s: &str) -> String {
        // Limited parsing of https://yaml.org/spec/1.2.2/#73-flow-scalar-styles
        // We assume input is well-formed and otherwise treat it as a plain string. In a real
        // parser, e.g. `'foo` would be invalid because it's missing a trailing `'`.
        // A value that is only a quote is a plain string too, where Java throws an exception.
        if let Some(inner) = s.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')) {
            inner.replace("''", "'")
        } else if let Some(inner) = s.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
            // Only support escaped `\` and `"`, nothing else.
            inner.replace("\\\"", "\"").replace("\\\\", "\\")
        } else {
            s.to_string()
        }
    }
}

pub struct Factory;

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
            let block_parser = YamlFrontMatterBlockParser::new(state.arena());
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
            assert!(!REGEX_METADATA.is_match(&format!("key: foo{line_terminator}")));
            assert!(!REGEX_METADATA_LIST.is_match(&format!(" - foo{line_terminator}")));
            assert!(!REGEX_METADATA_LITERAL.is_match(&format!("foo{line_terminator}")));
        }
    }
}
