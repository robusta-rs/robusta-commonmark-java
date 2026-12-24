use crate::{
    node::{Code, Text},
    parser::beta::{
        InlineContentParser, InlineContentParserFactory, InlineParserState, ParsedInline,
    },
    text::Characters,
};

/// Attempt to parse backticks, returning either a backtick code span or a literal sequence of backticks.
pub struct BackticksInlineParser;

impl InlineContentParser for BackticksInlineParser {
    fn try_parse<'a>(
        &mut self,
        inline_parser_state: &mut dyn InlineParserState<'a>,
    ) -> Option<ParsedInline<'a>> {
        let arena = inline_parser_state.arena();
        let scanner = inline_parser_state.scanner();
        let start = scanner.position();
        let opening_ticks = scanner.match_multiple('`');
        let after_opening = scanner.position();

        while scanner.find('`').is_some_and(|count| count > 0) {
            let before_closing = scanner.position();
            let count = scanner.match_multiple('`');
            if count == opening_ticks {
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
        Box::new(BackticksInlineParser)
    }
}
