use std::{rc::Rc, sync::LazyLock};

use regex::Regex;
use rustc_hash::FxHashSet;

use crate::{
    Arena,
    ext::gfm::alerts::{Alert, AlertTitle},
    node::{Node, NodeData},
    parser::{
        InlineParser, SourceLine, SourceLines,
        block::{
            AbstractBlockParser, BlockContinue, BlockParserFactory, BlockStart, MatchedBlockParser,
            ParserState,
        },
    },
    text::Characters,
};

// `\s` and `.` as Java matches them: `\s` is ASCII, and `.` is no line terminator
static ALERT_PATTERN_NO_CUSTOM_TITLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\[!([a-zA-Z]+)\][ \t\n\x0B\x0C\r]*$").expect("valid pattern"));
static ALERT_PATTERN_CUSTOM_TITLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\[!([a-zA-Z]+)\]([^\n\r\x{85}\x{2028}\x{2029}]*)$").expect("valid pattern")
});

pub struct AlertBlockParser<'a> {
    arena: &'a Arena<'a>,
    block: &'a Node<'a>,
    title_line: Option<SourceLine<'a>>,
}

impl<'a> AlertBlockParser<'a> {
    fn new(arena: &'a Arena<'a>, r#type: String, title_line: Option<SourceLine<'a>>) -> Self {
        let block = arena.alloc(NodeData::CustomBlock(Box::new(Alert::new(r#type))));
        Self { arena, block, title_line }
    }
}

impl<'a> AbstractBlockParser<'a> for AlertBlockParser<'a> {
    fn get_block(&self) -> &'a Node<'a> {
        self.block
    }

    fn is_container(&self) -> bool {
        true
    }

    fn can_contain(&self, _child_block: &'a Node<'a>) -> bool {
        true
    }

    fn try_continue(&self, state: &dyn ParserState<'a>) -> Option<BlockContinue> {
        // Same continuation rule as a block quote: line must start with `>`
        // (with up to 3 leading spaces, optional space after `>`)
        let line = state.get_line().get_content();
        let next_non_space = state.get_next_non_space_index();
        if state.get_indent() >= 4 || line.as_bytes().get(next_non_space) != Some(&b'>') {
            return BlockContinue::none();
        }

        let mut new_column = state.get_column() + state.get_indent() + 1;
        if Characters::is_space_or_tab(line, next_non_space + 1) {
            new_column += 1;
        }

        BlockContinue::at_column(new_column)
    }

    fn parse_inlines(&self, inline_parser: &mut dyn InlineParser<'a>) {
        let Some(title_line) = self.title_line.filter(|line| !line.get_content().is_empty()) else {
            return;
        };

        // Inline-parse the title in its own scope so delimiters are isolated from the body text. For example:
        //
        // > [!NOTE] 2*2 = 4
        // > But 3*3 = 9
        let title_node = self.arena.alloc(NodeData::CustomNode(Box::new(AlertTitle)));
        inline_parser.parse(SourceLines::of(title_line), title_node);

        // Set source spans on the title node from the source line
        if let Some(source_span) = title_line.get_source_span() {
            title_node.set_source_spans(vec![source_span]);
        }

        // Body blocks were attached as children during block parsing. Prepend the title.
        self.block.prepend_child(title_node);
    }
}

pub struct Factory {
    allowed_types: FxHashSet<String>,
    custom_titles_allowed: bool,
    nested_alerts_allowed: bool,
}

impl Factory {
    pub fn new(
        allowed_types: FxHashSet<String>,
        custom_titles_allowed: bool,
        nested_alerts_allowed: bool,
    ) -> Self {
        Self { allowed_types, custom_titles_allowed, nested_alerts_allowed }
    }
}

impl BlockParserFactory for Factory {
    fn try_start<'a>(
        &self,
        state: &dyn ParserState<'a>,
        matched_block_parser: &dyn MatchedBlockParser<'a>,
    ) -> Option<BlockStart<'a>> {
        if state.get_indent() >= 4 {
            return BlockStart::none();
        }

        let matched = matched_block_parser.get_matched_block_parser().get_block();
        if !self.nested_alerts_allowed && !Self::is_at_root(matched) {
            return BlockStart::none();
        }

        let line = state.get_line().get_content();
        let next_non_space = state.get_next_non_space_index();

        // Case A: Fresh start. Line begins with `>`.
        if line.as_bytes().get(next_non_space) == Some(&b'>') {
            return self.try_start_fresh(line, next_non_space, state);
        }

        // Case B: Promotion. We're already inside a `BlockQuote` whose body so far is empty (only blank `>` lines), and
        // the current line (already stripped of its `>` prefix by `BlockQuoteParser::try_continue`) is the marker.
        // Replace the active block quote with an alert.
        if matched.as_block_quote().is_some() && matched.get_first_child().is_none() {
            return self.try_start_fresh(line, next_non_space, state);
        }

        BlockStart::none()
    }
}

impl Factory {
    fn is_at_root<'a>(matched: &'a Node<'a>) -> bool {
        if matched.as_document().is_some() {
            return true;
        }

        // Case B: Promotion. The matched block is a top-level (`Document`-parented) `BlockQuote` that's still empty.
        matched.as_block_quote().is_some()
            && matched.get_first_child().is_none()
            && matched.get_parent().is_some_and(|parent| parent.as_document().is_some())
    }

    fn try_start_fresh<'a>(
        &self,
        line: &'a str,
        next_non_space: usize,
        state: &dyn ParserState<'a>,
    ) -> Option<BlockStart<'a>> {
        let starts_with_marker = line.as_bytes().get(next_non_space) == Some(&b'>');
        let after_gt = if !starts_with_marker {
            // Promotion path: the `>` has already been consumed by the active block quote's `try_continue`, so
            // `state.get_index()` points past it.
            state.get_index()
        } else if Characters::is_space_or_tab(line, next_non_space + 1) {
            next_non_space + 2
        } else {
            next_non_space + 1
        };

        let pattern = if self.custom_titles_allowed {
            &ALERT_PATTERN_CUSTOM_TITLE
        } else {
            &ALERT_PATTERN_NO_CUSTOM_TITLE
        };
        let captures = pattern.captures(&line[after_gt..])?;

        let r#type = captures[1].to_ascii_uppercase();
        if !self.allowed_types.contains(&r#type) {
            return BlockStart::none();
        }

        let title_line = captures.get(2).map(|title| {
            let mut abs_start = after_gt + title.start();
            let mut abs_end = after_gt + title.end();

            // Trim leading spaces/tabs
            while abs_start < abs_end && Characters::is_space_or_tab(line, abs_start) {
                abs_start += 1;
            }
            // Trim trailing spaces/tabs
            while abs_end > abs_start && Characters::is_space_or_tab(line, abs_end - 1) {
                abs_end -= 1;
            }

            state.get_line().substring(abs_start, abs_end)
        });

        // Consume the rest of the first line.
        let block_parser = AlertBlockParser::new(state.arena(), r#type, title_line);
        let mut start = BlockStart::of(vec![Rc::new(block_parser)]).at_index(line.len());

        // If we got here via the promotion path, replace the empty `BlockQuote`.
        let matched = state.get_active_block_parser().get_block();
        if matched.as_block_quote().is_some()
            && matched.get_first_child().is_none()
            && !starts_with_marker
        {
            #[expect(deprecated)]
            {
                start = start.replace_active_block_parser();
            }
        }

        Some(start)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patterns_match_as_in_java() {
        assert!(ALERT_PATTERN_NO_CUSTOM_TITLE.is_match("[!NOTE] \t\n\u{B}\u{C}\r"));
        for not_whitespace in ['\u{85}', '\u{A0}', '\u{2028}'] {
            assert!(!ALERT_PATTERN_NO_CUSTOM_TITLE.is_match(&format!("[!NOTE]{not_whitespace}")));
        }
        for line_terminator in ['\n', '\r', '\u{85}', '\u{2028}', '\u{2029}'] {
            assert!(!ALERT_PATTERN_CUSTOM_TITLE.is_match(&format!("[!NOTE] foo{line_terminator}")));
        }
    }
}
