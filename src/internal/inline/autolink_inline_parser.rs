use std::sync::LazyLock;

use regex::Regex;

use crate::{
    node::{Link, Text},
    parser::beta::{
        InlineContentParser, InlineContentParserFactory, InlineParserState, ParsedInline,
    },
    text::AsciiMatcher,
};

const ANGLE_BRACKETS: AsciiMatcher = AsciiMatcher::builder().c('<').c('>').build();

static URI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[a-zA-Z][a-zA-Z0-9.+-]{1,31}:[^<>\x00-\x20]*$").expect("valid pattern")
});

static EMAIL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[a-zA-Z0-9.!#$%&'*+/=?^_`{|}~-]+@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*$")
        .expect("valid pattern")
});

/// Attempt to parse an autolink (URL or email in pointy brackets).
pub struct AutolinkInlineParser;

impl InlineContentParser for AutolinkInlineParser {
    fn try_parse<'a>(
        &mut self,
        inline_parser_state: &mut dyn InlineParserState<'a>,
    ) -> Option<ParsedInline<'a>> {
        let arena = inline_parser_state.arena();
        let scanner = inline_parser_state.scanner();
        scanner.next();
        let text_start = scanner.position();
        if scanner.find_matcher(&ANGLE_BRACKETS).is_some_and(|count| count > 0) {
            if scanner.peek() != '>' {
                return ParsedInline::none();
            }

            let text_source = scanner.get_source(text_start, scanner.position());
            let content = arena.alloc_str(text_source.get_content());
            scanner.next();

            let destination = if URI.is_match(content) {
                Some(content)
            } else if EMAIL.is_match(content) {
                Some(arena.alloc_str(format!("mailto:{content}")))
            } else {
                None
            };

            if let Some(destination) = destination {
                let link = arena.alloc(Link::new(destination, None));
                let text = arena.alloc(Text::new(content));
                text.set_source_spans(text_source.get_source_spans());
                link.append_child(text);
                return ParsedInline::of(link, scanner.position());
            }
        }
        ParsedInline::none()
    }
}

pub struct Factory;

impl InlineContentParserFactory for Factory {
    fn get_trigger_characters(&self) -> &[char] {
        &['<']
    }

    fn create(&self) -> Box<dyn InlineContentParser> {
        Box::new(AutolinkInlineParser)
    }
}
