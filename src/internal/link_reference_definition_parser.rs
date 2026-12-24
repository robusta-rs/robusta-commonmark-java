use std::mem;

use crate::{
    Arena,
    node::{LinkReferenceDefinition, Node, SourceSpan},
    parser::{SourceLine, SourceLines, beta::Scanner},
};

use super::util::{escaping::Escaping, link_scanner::LinkScanner};

/// Parser for link reference definitions at the beginning of a paragraph.
///
/// See <https://spec.commonmark.org/0.31.2/#link-reference-definitions>.
pub struct LinkReferenceDefinitionParser<'a> {
    arena: &'a Arena<'a>,

    state: State,

    paragraph_lines: SourceLines<'a>,
    definitions: Vec<&'a Node<'a>>,
    source_spans: Vec<SourceSpan>,

    label: String,
    destination: &'a str,
    title_delimiter: char,
    title: Option<String>,
    reference_valid: bool,
    reference_source_span_count: usize,
}

impl<'a> LinkReferenceDefinitionParser<'a> {
    pub fn new(arena: &'a Arena<'a>) -> Self {
        Self {
            arena,
            state: State::StartDefinition,
            paragraph_lines: SourceLines::empty(),
            definitions: Vec::new(),
            source_spans: Vec::new(),
            label: String::new(),
            destination: "",
            title_delimiter: '\0',
            title: None,
            reference_valid: false,
            reference_source_span_count: 0,
        }
    }

    pub fn parse(&mut self, line: SourceLine<'a>) {
        self.paragraph_lines.add_line(line);
        if self.state == State::Paragraph {
            // We're in a paragraph now. Link reference definitions can only appear at the beginning, so once
            // we're in a paragraph, there's no going back.
            return;
        }

        let mut scanner = Scanner::of(SourceLines::of(line));
        while scanner.has_next() {
            let success = match self.state {
                State::StartDefinition => self.start_definition(&mut scanner),
                State::Label => self.label(&mut scanner),
                State::Destination => self.destination(&mut scanner),
                State::StartTitle => self.start_title(&mut scanner),
                State::Title => self.title(&mut scanner),
                State::Paragraph => unreachable!("Unknown parsing state: {:?}", self.state),
            };
            // Parsing failed, which means we fall back to treating text as a paragraph.
            if !success {
                self.state = State::Paragraph;
                // If parsing of the title part failed, we still have a valid reference that we can add, and we need to
                // do it before the source span for this line is added.
                self.finish_reference();
                return;
            }
        }
    }

    pub fn add_source_span(&mut self, source_span: SourceSpan) {
        self.source_spans.push(source_span);
        // Clearing paragraph_lines commits the current line to a valid definition. Its span arrives after parsing, so
        // record the boundary here.
        if self.paragraph_lines.is_empty() {
            self.reference_source_span_count = self.source_spans.len();
        }
    }

    /// The lines that are normal paragraph content, without newlines
    pub fn get_paragraph_lines(&self) -> &SourceLines<'a> {
        &self.paragraph_lines
    }

    pub fn get_paragraph_source_spans(&self) -> &[SourceSpan] {
        &self.source_spans
    }

    pub fn get_definitions(&mut self) -> &[&'a Node<'a>] {
        self.finish_reference();
        &self.definitions
    }

    #[cfg(test)]
    fn get_state(&self) -> State {
        self.state
    }

    pub fn remove_lines(&mut self, lines: usize) -> Vec<SourceSpan> {
        let l = self.paragraph_lines.get_lines();
        let removed_line_count = lines.min(l.len());
        let removed_span_count =
            removed_line_count.min(self.source_spans.len() - self.reference_source_span_count);
        self.paragraph_lines = SourceLines::of_lines(l[..l.len() - removed_line_count].to_vec());
        self.source_spans.split_off(self.source_spans.len() - removed_span_count)
    }

    fn start_definition(&mut self, scanner: &mut Scanner<'a>) -> bool {
        // Finish any outstanding references now. We don't do this earlier because we need addSourceSpan to have been
        // called before we do it.
        self.finish_reference();

        scanner.whitespace();
        if !scanner.next_char('[') {
            return false;
        }

        self.state = State::Label;
        self.label = String::new();

        if !scanner.has_next() {
            self.label.push('\n');
        }
        true
    }

    fn label(&mut self, scanner: &mut Scanner<'a>) -> bool {
        let start = scanner.position();
        if !LinkScanner::scan_link_label_content(scanner) {
            return false;
        }

        self.label.push_str(&scanner.get_source(start, scanner.position()).get_content());

        if !scanner.has_next() {
            // label might continue on next line
            self.label.push('\n');
            true
        } else if scanner.next_char(']') {
            // end of label
            if !scanner.next_char(':') {
                return false;
            }

            // spec: A link label can have at most 999 characters inside the square brackets.
            if LinkScanner::is_label_too_long(&self.label) {
                return false;
            }

            let normalized_label = Escaping::normalize_label_content(&self.label);
            if normalized_label.is_empty() {
                return false;
            }

            self.state = State::Destination;

            scanner.whitespace();
            true
        } else {
            false
        }
    }

    fn destination(&mut self, scanner: &mut Scanner<'a>) -> bool {
        scanner.whitespace();
        let start = scanner.position();
        if !LinkScanner::scan_link_destination(scanner) {
            return false;
        }

        let raw_destination =
            self.arena.alloc_str(scanner.get_source(start, scanner.position()).get_content());
        self.destination = if raw_destination.starts_with('<') {
            &raw_destination[1..raw_destination.len() - 1]
        } else {
            raw_destination
        };

        let whitespace = scanner.whitespace();
        if !scanner.has_next() {
            // Destination was at end of line, so this is a valid reference for sure (and maybe a title).
            // If not at end of line, wait for title to be valid first.
            self.reference_valid = true;
            self.paragraph_lines = SourceLines::empty();
        } else if whitespace == 0 {
            // spec: The title must be separated from the link destination by whitespace
            return false;
        }

        self.state = State::StartTitle;
        true
    }

    fn start_title(&mut self, scanner: &mut Scanner<'a>) -> bool {
        scanner.whitespace();
        if !scanner.has_next() {
            self.state = State::StartDefinition;
            return true;
        }

        let c = scanner.peek();
        self.title_delimiter = match c {
            '"' | '\'' => c,
            '(' => ')',
            _ => '\0',
        };

        if self.title_delimiter == '\0' {
            // There might be another reference instead, try that for the same character.
            self.state = State::StartDefinition;
        } else {
            self.state = State::Title;
            let mut title = String::new();
            scanner.next();
            if !scanner.has_next() {
                title.push('\n');
            }
            self.title = Some(title);
        }
        true
    }

    fn title(&mut self, scanner: &mut Scanner<'a>) -> bool {
        let start = scanner.position();
        if !LinkScanner::scan_link_title_content(scanner, self.title_delimiter) {
            // Invalid title, stop. Title collected so far must not be used.
            self.title = None;
            return false;
        }

        let title = self.title.get_or_insert_default();
        title.push_str(&scanner.get_source(start, scanner.position()).get_content());

        if !scanner.has_next() {
            // Title ran until the end of line, so continue on next line (until we find the delimiter)
            title.push('\n');
            return true;
        }

        // Skip delimiter character
        scanner.next();
        scanner.whitespace();
        if scanner.has_next() {
            // spec: No further non-whitespace characters may occur on the line.
            // Title collected so far must not be used.
            self.title = None;
            return false;
        }
        self.reference_valid = true;
        self.paragraph_lines = SourceLines::empty();

        // See if there's another definition.
        self.state = State::StartDefinition;
        true
    }

    fn finish_reference(&mut self) {
        if !self.reference_valid {
            return;
        }

        let label = self.arena.alloc_str(mem::take(&mut self.label));
        let d = self.arena.alloc_str(Escaping::unescape_string(self.destination));
        let t = self
            .title
            .take()
            .filter(|_| self.state != State::Title)
            .map(|title| self.arena.alloc_str(Escaping::unescape_string(&title).into_owned()));
        let definition = self.arena.alloc(LinkReferenceDefinition::new(label, d, t));
        definition.set_source_spans(
            self.source_spans.drain(..self.reference_source_span_count).collect(),
        );
        self.reference_source_span_count = 0;
        self.definitions.push(definition);

        self.reference_valid = false;
        self.destination = "";
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    // Looking for the start of a definition, i.e. `[`
    StartDefinition,
    // Parsing the label, i.e. `foo` within `[foo]`
    Label,
    // Parsing the destination, i.e. `/url` in `[foo]: /url`
    Destination,
    // Looking for the start of a title, i.e. the first `"` in `[foo]: /url "title"`
    StartTitle,
    // Parsing the content of the title, i.e. `title` in `[foo]: /url "title"`
    Title,

    // End state, no matter what kind of lines we add, they won't be references
    Paragraph,
}

#[cfg(test)]
mod tests {
    use crate::{
        Arena,
        node::{Node, SourceSpan},
        parser::SourceLine,
    };

    use super::{LinkReferenceDefinitionParser, State};

    #[test]
    fn test_start_label() {
        assert_state("[", State::Label, "[");
    }

    #[test]
    fn test_start_no_label() {
        let arena = Arena::new();
        let mut parser = LinkReferenceDefinitionParser::new(&arena);
        // Not a label
        assert_paragraph("a");
        // Can not go back to parsing link reference definitions
        parse(&mut parser, "a");
        parse(&mut parser, "[");
        assert_eq!(parser.get_state(), State::Paragraph);
        assert_paragraph_lines("a\n[", &parser);
    }

    #[test]
    fn test_empty_label() {
        assert_paragraph("[]: /");
        assert_paragraph("[ ]: /");
        assert_paragraph("[ \t\n\u{B}\u{C}\r ]: /");
    }

    #[test]
    fn test_label_colon() {
        assert_paragraph("[foo] : /");
    }

    #[test]
    fn test_label() {
        assert_state("[foo]:", State::Destination, "[foo]:");
        assert_state("[ foo ]:", State::Destination, "[ foo ]:");
    }

    #[test]
    fn test_label_invalid() {
        assert_paragraph("[foo[]:");
    }

    #[test]
    fn test_label_multiline() {
        let arena = Arena::new();
        let mut parser = LinkReferenceDefinitionParser::new(&arena);
        parse(&mut parser, "[two");
        assert_eq!(parser.get_state(), State::Label);
        parse(&mut parser, "lines]:");
        assert_eq!(parser.get_state(), State::Destination);
        parse(&mut parser, "/url");
        assert_eq!(parser.get_state(), State::StartTitle);
        assert_def(parser.get_definitions()[0], "two\nlines", "/url", None);
    }

    #[test]
    fn test_label_starts_with_newline() {
        let arena = Arena::new();
        let mut parser = LinkReferenceDefinitionParser::new(&arena);
        parse(&mut parser, "[");
        assert_eq!(parser.get_state(), State::Label);
        parse(&mut parser, "weird]:");
        assert_eq!(parser.get_state(), State::Destination);
        parse(&mut parser, "/url");
        assert_eq!(parser.get_state(), State::StartTitle);
        assert_def(parser.get_definitions()[0], "\nweird", "/url", None);
    }

    #[test]
    fn test_destination() {
        let arena = Arena::new();
        let mut parser = LinkReferenceDefinitionParser::new(&arena);
        parse(&mut parser, "[foo]: /url");
        assert_eq!(parser.get_state(), State::StartTitle);
        assert_paragraph_lines("", &parser);

        assert_eq!(parser.get_definitions().len(), 1);
        assert_def(parser.get_definitions()[0], "foo", "/url", None);

        parse(&mut parser, "[bar]: </url2>");
        assert_def(parser.get_definitions()[1], "bar", "/url2", None);
    }

    #[test]
    fn test_destination_invalid() {
        assert_paragraph("[foo]: <bar<>");
    }

    #[test]
    fn test_title() {
        let arena = Arena::new();
        let mut parser = LinkReferenceDefinitionParser::new(&arena);
        parse(&mut parser, "[foo]: /url 'title'");
        assert_eq!(parser.get_state(), State::StartDefinition);
        assert_paragraph_lines("", &parser);

        assert_eq!(parser.get_definitions().len(), 1);
        assert_def(parser.get_definitions()[0], "foo", "/url", Some("title"));
    }

    #[test]
    fn test_title_start_whitespace() {
        let arena = Arena::new();
        let mut parser = LinkReferenceDefinitionParser::new(&arena);
        parse(&mut parser, "[foo]: /url");
        assert_eq!(parser.get_state(), State::StartTitle);
        assert_paragraph_lines("", &parser);

        parse(&mut parser, "   ");

        assert_eq!(parser.get_state(), State::StartDefinition);
        assert_paragraph_lines("   ", &parser);

        assert_eq!(parser.get_definitions().len(), 1);
        assert_def(parser.get_definitions()[0], "foo", "/url", None);
    }

    #[test]
    fn test_title_multiline() {
        let arena = Arena::new();
        let mut parser = LinkReferenceDefinitionParser::new(&arena);
        parse(&mut parser, "[foo]: /url 'two");
        assert_eq!(parser.get_state(), State::Title);
        assert_paragraph_lines("[foo]: /url 'two", &parser);
        assert_eq!(parser.get_definitions().len(), 0);

        parse(&mut parser, "lines");
        assert_eq!(parser.get_state(), State::Title);
        assert_paragraph_lines("[foo]: /url 'two\nlines", &parser);
        assert_eq!(parser.get_definitions().len(), 0);

        parse(&mut parser, "'");
        assert_eq!(parser.get_state(), State::StartDefinition);
        assert_paragraph_lines("", &parser);

        assert_eq!(parser.get_definitions().len(), 1);
        assert_def(parser.get_definitions()[0], "foo", "/url", Some("two\nlines\n"));
    }

    #[test]
    fn test_title_multiline2() {
        let arena = Arena::new();
        let mut parser = LinkReferenceDefinitionParser::new(&arena);
        parse(&mut parser, "[foo]: /url '");
        assert_eq!(parser.get_state(), State::Title);
        parse(&mut parser, "title'");
        assert_eq!(parser.get_state(), State::StartDefinition);

        assert_def(parser.get_definitions()[0], "foo", "/url", Some("\ntitle"));
    }

    #[test]
    fn test_title_multiline3() {
        let arena = Arena::new();
        let mut parser = LinkReferenceDefinitionParser::new(&arena);
        parse(&mut parser, "[foo]: /url");
        assert_eq!(parser.get_state(), State::StartTitle);
        // Note that this looks like a valid title until we parse "bad", at which point we need to treat the whole line
        // as a paragraph line and discard any already parsed title.
        parse(&mut parser, "\"title\" bad");
        assert_eq!(parser.get_state(), State::Paragraph);

        assert_def(parser.get_definitions()[0], "foo", "/url", None);
    }

    #[test]
    fn test_title_multiline4() {
        let arena = Arena::new();
        let mut parser = LinkReferenceDefinitionParser::new(&arena);
        let definition_span = SourceSpan::of(0, 0, 0, 11);
        let title_span = SourceSpan::of(1, 0, 12, 6);
        let invalid_span = SourceSpan::of(2, 0, 19, 4);
        parse(&mut parser, "[foo]: /url");
        parser.add_source_span(definition_span);
        assert_eq!(parser.get_state(), State::StartTitle);
        parse(&mut parser, "(title");
        parser.add_source_span(title_span);
        assert_eq!(parser.get_state(), State::Title);
        parse(&mut parser, "foo(");
        parser.add_source_span(invalid_span);
        assert_eq!(parser.get_state(), State::Paragraph);

        assert_def(parser.get_definitions()[0], "foo", "/url", None);
        assert_eq!(*parser.get_definitions()[0].get_source_spans(), [definition_span]);
        assert_paragraph_lines("(title\nfoo(", &parser);
        assert_eq!(parser.get_paragraph_source_spans(), [title_span, invalid_span]);
    }

    #[test]
    fn test_unclosed_multiline_title_keeps_paragraph_source_spans() {
        let arena = Arena::new();
        let mut parser = LinkReferenceDefinitionParser::new(&arena);
        let definition_span = SourceSpan::of(0, 0, 0, 11);
        let paragraph_span = SourceSpan::of(1, 0, 12, 14);

        parse(&mut parser, "[foo]: /url");
        parser.add_source_span(definition_span);
        parse(&mut parser, "(partial title");
        parser.add_source_span(paragraph_span);

        let definitions = parser.get_definitions();

        assert_eq!(definitions.len(), 1);
        assert_def(definitions[0], "foo", "/url", None);
        assert_eq!(*definitions[0].get_source_spans(), [definition_span]);
        assert_paragraph_lines("(partial title", &parser);
        assert_eq!(parser.get_paragraph_source_spans(), [paragraph_span]);
    }

    #[test]
    fn test_multiline_title_with_trailing_garbage_keeps_paragraph_source_spans() {
        let arena = Arena::new();
        let mut parser = LinkReferenceDefinitionParser::new(&arena);
        let definition_span = SourceSpan::of(0, 0, 0, 11);
        let title_span = SourceSpan::of(1, 0, 12, 6);
        let invalid_span = SourceSpan::of(2, 0, 19, 18);

        parse(&mut parser, "[foo]: /url");
        parser.add_source_span(definition_span);
        parse(&mut parser, "\"title");
        parser.add_source_span(title_span);
        parse(&mut parser, "continued\" garbage");
        parser.add_source_span(invalid_span);

        let definitions = parser.get_definitions();

        assert_eq!(definitions.len(), 1);
        assert_def(definitions[0], "foo", "/url", None);
        assert_eq!(*definitions[0].get_source_spans(), [definition_span]);
        assert_paragraph_lines("\"title\ncontinued\" garbage", &parser);
        assert_eq!(parser.get_paragraph_source_spans(), [title_span, invalid_span]);
    }

    #[test]
    fn test_remove_lines_preserves_committed_reference_source_spans() {
        let arena = Arena::new();
        let mut parser = LinkReferenceDefinitionParser::new(&arena);
        let definition_span = SourceSpan::of(0, 0, 0, 11);
        let title_span = SourceSpan::of(1, 0, 12, 6);

        parse(&mut parser, "[foo]: /url");
        parser.add_source_span(definition_span);
        parse(&mut parser, "\"title");
        parser.add_source_span(title_span);

        let removed = parser.remove_lines(usize::MAX);

        assert_eq!(removed, [title_span]);
        let definitions = parser.get_definitions();
        assert_eq!(definitions.len(), 1);
        assert_def(definitions[0], "foo", "/url", None);
        assert_eq!(*definitions[0].get_source_spans(), [definition_span]);
        assert_paragraph_lines("", &parser);
        assert!(parser.get_paragraph_source_spans().is_empty());
    }

    #[test]
    fn test_remove_lines_without_paragraph_lines_preserves_committed_reference_source_spans() {
        let arena = Arena::new();
        let mut parser = LinkReferenceDefinitionParser::new(&arena);
        let definition_span = SourceSpan::of(0, 0, 0, 11);

        parse(&mut parser, "[foo]: /url");
        parser.add_source_span(definition_span);

        let removed = parser.remove_lines(usize::MAX);

        assert!(removed.is_empty());
        let definitions = parser.get_definitions();
        assert_eq!(definitions.len(), 1);
        assert_def(definitions[0], "foo", "/url", None);
        assert_eq!(*definitions[0].get_source_spans(), [definition_span]);
        assert_paragraph_lines("", &parser);
        assert!(parser.get_paragraph_source_spans().is_empty());
    }

    #[test]
    fn test_title_invalid() {
        assert_paragraph("[foo]: /url (invalid(");
        assert_paragraph("[foo]: </url>'title'");
        assert_paragraph("[foo]: /url 'title' INVALID");
    }

    fn parse<'a>(parser: &mut LinkReferenceDefinitionParser<'a>, content: &'a str) {
        parser.parse(SourceLine::of(content, None));
    }

    #[track_caller]
    fn assert_paragraph(input: &str) {
        assert_state(input, State::Paragraph, input);
    }

    #[track_caller]
    fn assert_state(input: &str, state: State, paragraph_content: &str) {
        let arena = Arena::new();
        let mut parser = LinkReferenceDefinitionParser::new(&arena);
        parser.parse(SourceLine::of(input, None));
        assert_eq!(parser.get_state(), state);
        assert_paragraph_lines(paragraph_content, &parser);
    }

    #[track_caller]
    fn assert_def(def: &Node, label: &str, destination: &str, title: Option<&str>) {
        let def = def.as_link_reference_definition().unwrap();
        assert_eq!(def.get_label(), label);
        assert_eq!(def.get_destination(), destination);
        assert_eq!(def.get_title(), title);
    }

    #[track_caller]
    fn assert_paragraph_lines(expected_content: &str, parser: &LinkReferenceDefinitionParser) {
        assert_eq!(parser.get_paragraph_lines().get_content(), expected_content);
    }
}
