use crate::{
    internal::util::link_scanner::LinkScanner,
    node::{HardLineBreak, Text},
};

use super::{
    inline_content_parser::InlineContentParser, inline_parser_state::InlineParserState,
    parsed_inline::ParsedInline,
};

/// Parse a backslash-escaped special character, adding either the escaped  character, a hard line break
/// (if the backslash is followed by a newline), or a literal backslash to the block's children.
pub struct BackslashInlineParser;

impl InlineContentParser for BackslashInlineParser {
    fn try_parse<'a>(
        &self,
        inline_parser_state: &mut dyn InlineParserState<'a>,
    ) -> Option<ParsedInline<'a>> {
        let arena = inline_parser_state.arena();
        let scanner = inline_parser_state.scanner();
        // Backslash
        scanner.next();

        let next = scanner.peek();
        if next == '\n' {
            scanner.next();
            ParsedInline::of(arena.alloc(HardLineBreak), scanner.position())
        } else if LinkScanner::is_escapable(next) {
            let start = scanner.position();
            scanner.next();
            let literal =
                arena.alloc_str(scanner.get_source(start, scanner.position()).get_content());
            ParsedInline::of(arena.alloc(Text::new(literal)), scanner.position())
        } else {
            ParsedInline::of(arena.alloc(Text::new("\\")), scanner.position())
        }
    }
}
