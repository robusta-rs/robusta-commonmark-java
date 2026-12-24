use crate::{
    Arena,
    node::HtmlInline,
    parser::beta::{
        InlineContentParser, InlineContentParserFactory, InlineParserState, ParsedInline, Position,
        Scanner,
    },
    text::{AsciiMatcher, CharMatcher},
};

const ASCII_LETTER: AsciiMatcher = AsciiMatcher::builder().range('A', 'Z').range('a', 'z').build();

// spec: A tag name consists of an ASCII letter followed by zero or more ASCII letters, digits, or hyphens (-).
const TAG_NAME_START: AsciiMatcher = ASCII_LETTER;
const TAG_NAME_CONTINUE: AsciiMatcher = TAG_NAME_START.new_builder().range('0', '9').c('-').build();

// spec: An attribute name consists of an ASCII letter, _, or :, followed by zero or more ASCII letters, digits,
// _, ., :, or -. (Note: This is the XML specification restricted to ASCII. HTML5 is laxer.)
const ATTRIBUTE_START: AsciiMatcher = ASCII_LETTER.new_builder().c('_').c(':').build();
const ATTRIBUTE_CONTINUE: AsciiMatcher =
    ATTRIBUTE_START.new_builder().range('0', '9').c('.').c('-').build();

// spec: An unquoted attribute value is a nonempty string of characters not including whitespace, ", ', =, <, >, or `.
#[rustfmt::skip]
const ATTRIBUTE_VALUE_END: AsciiMatcher = AsciiMatcher::builder()
    .c(' ').c('\t').c('\n').c('\x0B').c('\x0C').c('\r')
    .c('"').c('\'').c('=').c('<').c('>').c('`')
    .build();

/// Attempt to parse inline HTML.
#[derive(Default)]
pub struct HtmlInlineParser {
    // A scan that ran to the end of the input without finding the terminator it was looking for proves that no later scan
    // in the same inline snippet can find it either (inline parsing only moves forward). Remembering that stops each `<`
    // from scanning the rest of the input again, which would be quadratic for input like `<!--` repeated many times. A
    // parser is created for each inline snippet, so these don't need to be reset.
    no_processing_instruction_end: bool,
    no_comment_end: bool,
    no_cdata_end: bool,
    no_declaration_end: bool,
}

impl InlineContentParser for HtmlInlineParser {
    fn try_parse<'a>(
        &mut self,
        inline_parser_state: &mut dyn InlineParserState<'a>,
    ) -> Option<ParsedInline<'a>> {
        let arena = inline_parser_state.arena();
        let scanner = inline_parser_state.scanner();
        let start = scanner.position();
        // Skip over `<`
        scanner.next();

        let c = scanner.peek();
        if TAG_NAME_START.matches(c) {
            if Self::try_open_tag(scanner) {
                return Self::html_inline(arena, start, scanner);
            }
        } else if c == '/' {
            if Self::try_closing_tag(scanner) {
                return Self::html_inline(arena, start, scanner);
            }
        } else if c == '?' {
            if self.try_processing_instruction(scanner) {
                return Self::html_inline(arena, start, scanner);
            }
        } else if c == '!' {
            // comment, declaration or CDATA
            scanner.next();
            let c = scanner.peek();
            if c == '-' {
                if self.try_comment(scanner) {
                    return Self::html_inline(arena, start, scanner);
                }
            } else if c == '[' {
                if self.try_cdata(scanner) {
                    return Self::html_inline(arena, start, scanner);
                }
            } else if ASCII_LETTER.matches(c) && self.try_declaration(scanner) {
                return Self::html_inline(arena, start, scanner);
            }
        }

        ParsedInline::none()
    }
}

impl HtmlInlineParser {
    fn html_inline<'a>(
        arena: &'a Arena<'a>,
        start: Position,
        scanner: &Scanner<'a>,
    ) -> Option<ParsedInline<'a>> {
        let text = arena.alloc_str(scanner.get_source(start, scanner.position()).get_content());
        let node = HtmlInline::default();
        node.set_literal(text);
        ParsedInline::of(arena.alloc(node), scanner.position())
    }

    fn try_open_tag(scanner: &mut Scanner<'_>) -> bool {
        // spec: An open tag consists of a < character, a tag name, zero or more attributes, optional whitespace,
        // an optional / character, and a > character.
        scanner.next();
        scanner.match_(&TAG_NAME_CONTINUE);
        let mut whitespace = scanner.whitespace() >= 1;
        // spec: An attribute consists of whitespace, an attribute name, and an optional attribute value specification.
        while whitespace && scanner.match_(&ATTRIBUTE_START) >= 1 {
            scanner.match_(&ATTRIBUTE_CONTINUE);
            // spec: An attribute value specification consists of optional whitespace, a = character,
            // optional whitespace, and an attribute value.
            whitespace = scanner.whitespace() >= 1;
            if scanner.next_char('=') {
                scanner.whitespace();
                let value_start = scanner.peek();
                if value_start == '\'' || value_start == '"' {
                    scanner.next();
                    if scanner.find(value_start).is_none() {
                        return false;
                    }
                    scanner.next();
                } else if scanner.find_matcher(&ATTRIBUTE_VALUE_END).is_none_or(|count| count == 0)
                {
                    return false;
                }

                // Whitespace is required between attributes
                whitespace = scanner.whitespace() >= 1;
            }
        }

        scanner.next_char('/');
        scanner.next_char('>')
    }

    fn try_closing_tag(scanner: &mut Scanner<'_>) -> bool {
        // spec: A closing tag consists of the string </, a tag name, optional whitespace, and the character >.
        scanner.next();
        if scanner.match_(&TAG_NAME_START) >= 1 {
            scanner.match_(&TAG_NAME_CONTINUE);
            scanner.whitespace();
            return scanner.next_char('>');
        }
        false
    }

    fn try_processing_instruction(&mut self, scanner: &mut Scanner<'_>) -> bool {
        // spec: A processing instruction consists of the string <?, a string of characters not including the string ?>,
        // and the string ?>.
        if self.no_processing_instruction_end {
            return false;
        }
        scanner.next();
        let mut found = scanner.find('?');
        while found.is_some_and(|count| count > 0) {
            scanner.next();
            if scanner.next_char('>') {
                return true;
            }
            found = scanner.find('?');
        }
        // The loop also ends when a `?` is found directly at the current position, which is not the end of the input, so
        // only remember the miss when the scan really did reach the end.
        self.no_processing_instruction_end = found.is_none();
        false
    }

    fn try_comment(&mut self, scanner: &mut Scanner<'_>) -> bool {
        // spec: An [HTML comment](@) consists of `<!-->`, `<!--->`, or  `<!--`, a string of
        // characters not including the string `-->`, and `-->` (see the
        // [HTML spec](https://html.spec.whatwg.org/multipage/parsing.html#markup-declaration-open-state)).

        if self.no_comment_end {
            // Both `<!-->` and `<!--->` contain `-->` themselves, so this can't skip a valid short comment either.
            return false;
        }

        // Skip first `-`
        scanner.next();
        if !scanner.next_char('-') {
            return false;
        }

        if scanner.next_char('>') || scanner.next_str("->") {
            return true;
        }

        while scanner.find('-').is_some() {
            if scanner.next_str("-->") {
                return true;
            }
            scanner.next();
        }

        // The loop above only ends when the scan reached the end of the input.
        self.no_comment_end = true;
        false
    }

    fn try_cdata(&mut self, scanner: &mut Scanner<'_>) -> bool {
        // spec: A CDATA section consists of the string <![CDATA[, a string of characters not including the string ]]>,
        // and the string ]]>.

        if self.no_cdata_end {
            return false;
        }

        // Skip `[`
        scanner.next();

        if scanner.next_str("CDATA[") {
            while scanner.find(']').is_some() {
                if scanner.next_str("]]>") {
                    return true;
                }
                scanner.next();
            }
            // The loop above only ends when the scan reached the end of the input.
            self.no_cdata_end = true;
        }

        false
    }

    fn try_declaration(&mut self, scanner: &mut Scanner<'_>) -> bool {
        // spec: A declaration consists of the string <!, an ASCII letter, zero or more characters not including
        // the character >, and the character >.
        if self.no_declaration_end {
            return false;
        }
        scanner.match_(&ASCII_LETTER);
        if scanner.whitespace() == 0 {
            return false;
        }
        if scanner.find('>').is_some() {
            scanner.next();
            return true;
        }
        // `find` only finds nothing when it reached the end of the input.
        self.no_declaration_end = true;
        false
    }
}

pub struct Factory;

impl InlineContentParserFactory for Factory {
    fn get_trigger_characters(&self) -> &[char] {
        &['<']
    }

    fn create(&self) -> Box<dyn InlineContentParser> {
        Box::new(HtmlInlineParser::default())
    }
}
