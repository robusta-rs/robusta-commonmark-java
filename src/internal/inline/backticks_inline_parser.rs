use rustc_hash::FxHashMap;

use crate::{
    node::{Code, Text},
    parser::beta::{
        InlineContentParser, InlineContentParserFactory, InlineParserState, ParsedInline, Position,
    },
    text::Characters,
};

/// Attempt to parse backticks, returning either a backtick code span or a literal sequence of backticks.
#[derive(Default)]
pub struct BackticksInlineParser {
    /// Keep track of positions of backtick runs to avoid repeated scanning with pathological inputs
    backtick_positions: FxHashMap<usize, Position>,
    scanned_to_end: bool,
}

impl InlineContentParser for BackticksInlineParser {
    fn try_parse<'a>(
        &mut self,
        inline_parser_state: &mut dyn InlineParserState<'a>,
    ) -> Option<ParsedInline<'a>> {
        let arena = inline_parser_state.arena();
        let scanner = inline_parser_state.scanner();
        let start = scanner.position();
        let opening_length = scanner.match_multiple('`');
        let after_opening = scanner.position();

        if self.scanned_to_end {
            let potential_closer = self.backtick_positions.get(&opening_length);
            if potential_closer.is_none_or(|potential_closer| *potential_closer <= start) {
                // We have already scanned the whole input before and know there's no matching closer, so no need to scan
                // again; this is plain text.
                let source = scanner.get_source(start, after_opening);
                let text = arena.alloc(Text::new(arena.alloc_str(source.get_content())));
                return ParsedInline::of(text, after_opening);
            }
        }

        while scanner.find('`').is_some_and(|count| count > 0) {
            let before_closing = scanner.position();
            let length = scanner.match_multiple('`');
            // Keep track of last position of backticks run of this length. Once the whole input has been scanned, the
            // map already holds the last positions, so don't overwrite them with earlier ones.
            if !self.scanned_to_end {
                self.backtick_positions.insert(length, before_closing);
            }
            if length == opening_length {
                let mut content = scanner.get_source(after_opening, before_closing).get_content();
                if content.contains('\n') {
                    content = content.replace('\n', " ").into();
                }
                let mut content = arena.alloc_str(content);

                // spec: If the resulting string both begins and ends with a space character, but does not consist
                // entirely of space characters, a single space character is removed from the front and back.
                if content.len() >= 3
                    && content.starts_with(' ')
                    && content.ends_with(' ')
                    && Characters::has_non_space(content)
                {
                    content = &content[1..content.len() - 1];
                }

                return ParsedInline::of(arena.alloc(Code::new(content)), scanner.position());
            }
        }

        // Once we've scanned through the whole input, we have positions of any potential closing backticks (of any
        // length).
        self.scanned_to_end = true;

        // If we got here, we didn't find a matching closing backtick sequence.
        let source = scanner.get_source(start, after_opening);
        let text = arena.alloc(Text::new(arena.alloc_str(source.get_content())));
        ParsedInline::of(text, after_opening)
    }
}

pub struct Factory;

impl InlineContentParserFactory for Factory {
    fn get_trigger_characters(&self) -> &[char] {
        &['`']
    }

    fn create(&self) -> Box<dyn InlineContentParser> {
        Box::new(BackticksInlineParser::default())
    }
}
