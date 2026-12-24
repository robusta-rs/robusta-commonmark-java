use crate::{
    Arena,
    internal::util::html5_entities::Html5Entities,
    node::Text,
    parser::beta::{
        InlineContentParser, InlineContentParserFactory, InlineParserState, ParsedInline, Position,
        Scanner,
    },
    text::{AsciiMatcher, CharMatcher},
};

const HEX: AsciiMatcher =
    AsciiMatcher::builder().range('0', '9').range('A', 'F').range('a', 'f').build();
const DEC: AsciiMatcher = AsciiMatcher::builder().range('0', '9').build();
const ENTITY_START: AsciiMatcher = AsciiMatcher::builder().range('A', 'Z').range('a', 'z').build();
const ENTITY_CONTINUE: AsciiMatcher = ENTITY_START.new_builder().range('0', '9').build();

/// Attempts to parse an HTML entity or numeric character reference.
pub struct EntityInlineParser;

impl InlineContentParser for EntityInlineParser {
    fn try_parse<'a>(
        &mut self,
        inline_parser_state: &mut dyn InlineParserState<'a>,
    ) -> Option<ParsedInline<'a>> {
        let arena = inline_parser_state.arena();
        let scanner = inline_parser_state.scanner();
        let start = scanner.position();
        // Skip `&`
        scanner.next();

        let c = scanner.peek();
        if c == '#' {
            // Numeric
            scanner.next();
            if scanner.next_char('x') || scanner.next_char('X') {
                let digits = scanner.match_(&HEX);
                if (1..=6).contains(&digits) && scanner.next_char(';') {
                    return Self::entity(arena, scanner, start);
                }
            } else {
                let digits = scanner.match_(&DEC);
                if (1..=7).contains(&digits) && scanner.next_char(';') {
                    return Self::entity(arena, scanner, start);
                }
            }
        } else if ENTITY_START.matches(c) {
            scanner.match_(&ENTITY_CONTINUE);
            if scanner.next_char(';') {
                return Self::entity(arena, scanner, start);
            }
        }

        ParsedInline::none()
    }
}

impl EntityInlineParser {
    fn entity<'a>(
        arena: &'a Arena<'a>,
        scanner: &Scanner<'a>,
        start: Position,
    ) -> Option<ParsedInline<'a>> {
        let text = arena.alloc_str(scanner.get_source(start, scanner.position()).get_content());
        let literal = arena.alloc_str(Html5Entities::entity_to_string(text));
        ParsedInline::of(arena.alloc(Text::new(literal)), scanner.position())
    }
}

pub struct Factory;

impl InlineContentParserFactory for Factory {
    fn get_trigger_characters(&self) -> &[char] {
        &['&']
    }

    fn create(&self) -> Box<dyn InlineContentParser> {
        Box::new(EntityInlineParser)
    }
}
