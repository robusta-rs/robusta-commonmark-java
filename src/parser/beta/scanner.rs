use crate::{
    node::SourceSpan,
    parser::{SourceLine, SourceLines},
    text::CharMatcher,
};

use super::Position;

/// Reads the characters of source lines, with a `\n` between lines.
///
/// It moves by whole characters, where commonmark-java's moves by UTF-16 code units.
pub struct Scanner<'a> {
    // Lines without newlines at the end. The scanner will yield `\n` between lines because they're significant for
    // parsing and the final output. There is no `\n` after the last line.
    lines: Vec<SourceLine<'a>>,
    // Which line we're at.
    line_index: usize,
    // The index within the line. If index == length(), we pretend that there's a `\n` and only advance after we yield
    // that.
    index: usize,
    // Current line or "" if at the end of the lines
    line: &'a str,
}

impl<'a> Scanner<'a> {
    /// Character representing the end of input source (or outside of the text in case of the "previous" methods).
    ///
    /// Note that we can use NULL to represent this because CommonMark does not allow those in the input (we replace them
    /// in the beginning of parsing).
    pub const END: char = '\0';

    fn new(lines: Vec<SourceLine<'a>>, line_index: usize, index: usize) -> Self {
        let mut scanner = Self { lines, line_index, index, line: "" };
        if !scanner.lines.is_empty() {
            scanner.check_position(line_index, index);
            scanner.line = scanner.lines[line_index].get_content();
        }
        scanner
    }

    pub fn of(lines: SourceLines<'a>) -> Self {
        Self::new(lines.into_lines(), 0, 0)
    }

    pub fn peek(&self) -> char {
        match self.line.as_bytes().get(self.index) {
            Some(b) if b.is_ascii() => char::from(*b),
            Some(_) => self.line[self.index..].chars().next().unwrap_or(Self::END),
            None if self.line_index + 1 < self.lines.len() => '\n',
            // Don't return newline for end of last line
            None => Self::END,
        }
    }

    /// The same as [`Self::peek`], as a `char` is a code point.
    pub fn peek_code_point(&self) -> char {
        self.peek()
    }

    pub fn peek_previous_code_point(&self) -> char {
        if self.index > 0 {
            self.line[..self.index].chars().next_back().unwrap_or(Self::END)
        } else if self.line_index > 0 {
            '\n'
        } else {
            Self::END
        }
    }

    pub fn has_next(&self) -> bool {
        // No newline at end of last line
        self.index < self.line.len() || self.line_index + 1 < self.lines.len()
    }

    pub fn next(&mut self) {
        if self.index < self.line.len() {
            self.index += self.peek().len_utf8();
        } else {
            self.line_index += 1;
            self.line = self.lines.get(self.line_index).map_or("", |line| line.get_content());
            self.index = 0;
        }
    }

    /// Check if the specified char (including newline characters) is next and advance the position.
    ///
    /// Returns true if matched and position was advanced, false otherwise.
    pub fn next_char(&mut self, c: char) -> bool {
        if self.peek() == c {
            self.next();
            true
        } else {
            false
        }
    }

    /// Check if we have the specified content on the line and advanced the position. Note that if you want to match
    /// newline characters, use [`Self::next_char`].
    ///
    /// Returns true if matched and position was advanced, false otherwise.
    pub fn next_str(&mut self, content: &str) -> bool {
        if self.index < self.line.len() && self.line[self.index..].starts_with(content) {
            self.index += content.len();
            true
        } else {
            false
        }
    }

    pub fn match_multiple(&mut self, c: char) -> usize {
        let mut count = 0;
        while self.peek() == c {
            count += 1;
            self.next();
        }
        count
    }

    pub fn match_<M: CharMatcher>(&mut self, matcher: &M) -> usize {
        let mut count = 0;
        while matcher.matches(self.peek()) {
            count += 1;
            self.next();
        }
        count
    }

    pub fn whitespace(&mut self) -> usize {
        let mut count = 0;
        while matches!(self.peek(), ' ' | '\t' | '\n' | '\x0B' | '\x0C' | '\r') {
            count += 1;
            self.next();
        }
        count
    }

    /// Advances to the character and returns how many were skipped, or advances to the end and returns `None`.
    pub fn find(&mut self, c: char) -> Option<usize> {
        let mut count = 0;
        loop {
            let cur = self.peek();
            if cur == Self::END {
                return None;
            } else if cur == c {
                return Some(count);
            }
            count += 1;
            self.next();
        }
    }

    /// As [`Self::find`], for the first character that matches.
    pub fn find_matcher<M: CharMatcher>(&mut self, matcher: &M) -> Option<usize> {
        let mut count = 0;
        loop {
            let c = self.peek();
            if c == Self::END {
                return None;
            } else if matcher.matches(c) {
                return Some(count);
            }
            count += 1;
            self.next();
        }
    }

    // Don't expose the int index, because it would be good if we could switch input to a List<String> of lines later
    // instead of one contiguous String.
    pub fn position(&self) -> Position {
        Position::new(self.line_index, self.index)
    }

    /// # Panics
    ///
    /// If the position is of another scanner and out of range for this one.
    pub fn set_position(&mut self, position: Position) {
        self.check_position(position.line_index, position.index);
        self.line_index = position.line_index;
        self.index = position.index;
        self.line = self.lines[self.line_index].get_content();
    }

    /// # Panics
    ///
    /// If the positions are of another scanner and out of range for this one.
    pub fn get_source(&self, begin: Position, end: Position) -> SourceLines<'a> {
        if begin.line_index == end.line_index {
            // Shortcut for common case of text from a single line
            let line = self.lines[begin.line_index];
            let new_content = &line.get_content()[begin.index..end.index];
            let new_source_span = line.get_source_span().map(|source_span| {
                let column_index = source_span.get_column_index() + begin.index;
                SourceSpan::of(
                    source_span.get_line_index(),
                    column_index,
                    new_content.len() as isize,
                )
            });
            SourceLines::of(SourceLine::of(new_content, new_source_span))
        } else {
            let mut source_lines = SourceLines::empty();

            let first_line = self.lines[begin.line_index];
            source_lines
                .add_line(first_line.substring(begin.index, first_line.get_content().len()));

            // Lines between begin and end (we are appending the full line)
            for line in &self.lines[begin.line_index + 1..end.line_index] {
                source_lines.add_line(*line);
            }

            let last_line = self.lines[end.line_index];
            source_lines.add_line(last_line.substring(0, end.index));
            source_lines
        }
    }

    fn check_position(&self, line_index: usize, index: usize) {
        assert!(
            line_index < self.lines.len(),
            "Line index {line_index} out of range, number of lines: {}",
            self.lines.len()
        );
        let line = self.lines[line_index].get_content();
        assert!(index <= line.len(), "Index {index} out of range, line length: {}", line.len());
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        node::SourceSpan,
        parser::{SourceLine, SourceLines},
    };

    use super::Scanner;

    #[test]
    fn test_next() {
        let mut scanner = Scanner::new(vec![SourceLine::of("foo bar", None)], 0, 4);
        assert_eq!(scanner.peek(), 'b');
        scanner.next();
        assert_eq!(scanner.peek(), 'a');
        scanner.next();
        assert_eq!(scanner.peek(), 'r');
        scanner.next();
        assert_eq!(scanner.peek(), '\0');
    }

    #[test]
    fn test_multiple_lines() {
        let mut scanner =
            Scanner::new(vec![SourceLine::of("ab", None), SourceLine::of("cde", None)], 0, 0);
        assert!(scanner.has_next());
        assert_eq!(scanner.peek_previous_code_point(), '\0');
        assert_eq!(scanner.peek(), 'a');
        scanner.next();

        assert!(scanner.has_next());
        assert_eq!(scanner.peek_previous_code_point(), 'a');
        assert_eq!(scanner.peek(), 'b');
        scanner.next();

        assert!(scanner.has_next());
        assert_eq!(scanner.peek_previous_code_point(), 'b');
        assert_eq!(scanner.peek(), '\n');
        scanner.next();

        assert!(scanner.has_next());
        assert_eq!(scanner.peek_previous_code_point(), '\n');
        assert_eq!(scanner.peek(), 'c');
        scanner.next();

        assert!(scanner.has_next());
        assert_eq!(scanner.peek_previous_code_point(), 'c');
        assert_eq!(scanner.peek(), 'd');
        scanner.next();

        assert!(scanner.has_next());
        assert_eq!(scanner.peek_previous_code_point(), 'd');
        assert_eq!(scanner.peek(), 'e');
        scanner.next();

        assert!(!scanner.has_next());
        assert_eq!(scanner.peek_previous_code_point(), 'e');
        assert_eq!(scanner.peek(), '\0');
    }

    #[test]
    fn test_code_points() {
        let mut scanner = Scanner::new(vec![SourceLine::of("\u{1F60A}", None)], 0, 0);

        assert!(scanner.has_next());
        assert_eq!(scanner.peek_previous_code_point(), '\0');
        assert_eq!(scanner.peek_code_point(), '\u{1F60A}');
        scanner.next();

        assert!(!scanner.has_next());
        assert_eq!(scanner.peek_previous_code_point(), '\u{1F60A}');
        assert_eq!(scanner.peek_code_point(), '\0');
    }

    #[test]
    fn test_text_between() {
        let mut scanner = Scanner::new(
            vec![
                SourceLine::of("ab", Some(SourceSpan::of(10, 3, 2))),
                SourceLine::of("cde", Some(SourceSpan::of(11, 4, 3))),
            ],
            0,
            0,
        );

        let start = scanner.position();

        scanner.next();
        assert_source_lines(
            &scanner.get_source(start, scanner.position()),
            "a",
            &[SourceSpan::of(10, 3, 1)],
        );

        let after_a = scanner.position();

        scanner.next();
        assert_source_lines(
            &scanner.get_source(start, scanner.position()),
            "ab",
            &[SourceSpan::of(10, 3, 2)],
        );

        let after_b = scanner.position();

        scanner.next();
        assert_source_lines(
            &scanner.get_source(start, scanner.position()),
            "ab\n",
            &[SourceSpan::of(10, 3, 2)],
        );

        scanner.next();
        assert_source_lines(
            &scanner.get_source(start, scanner.position()),
            "ab\nc",
            &[SourceSpan::of(10, 3, 2), SourceSpan::of(11, 4, 1)],
        );

        scanner.next();
        assert_source_lines(
            &scanner.get_source(start, scanner.position()),
            "ab\ncd",
            &[SourceSpan::of(10, 3, 2), SourceSpan::of(11, 4, 2)],
        );

        scanner.next();
        assert_source_lines(
            &scanner.get_source(start, scanner.position()),
            "ab\ncde",
            &[SourceSpan::of(10, 3, 2), SourceSpan::of(11, 4, 3)],
        );

        assert_source_lines(
            &scanner.get_source(after_a, scanner.position()),
            "b\ncde",
            &[SourceSpan::of(10, 4, 1), SourceSpan::of(11, 4, 3)],
        );

        assert_source_lines(
            &scanner.get_source(after_b, scanner.position()),
            "\ncde",
            &[SourceSpan::of(11, 4, 3)],
        );
    }

    #[test]
    fn next_string() {
        let mut scanner = Scanner::of(SourceLines::of_lines(vec![
            SourceLine::of("hey ya", None),
            SourceLine::of("hi", None),
        ]));
        assert!(!scanner.next_str("hoy"));
        assert!(scanner.next_str("hey"));
        assert!(scanner.next_char(' '));
        assert!(!scanner.next_str("yo"));
        assert!(scanner.next_str("ya"));
        assert!(!scanner.next_str(" "));
    }

    #[track_caller]
    fn assert_source_lines(
        source_lines: &SourceLines,
        expected_content: &str,
        expected_source_spans: &[SourceSpan],
    ) {
        assert_eq!(source_lines.get_content(), expected_content);
        assert_eq!(source_lines.get_source_spans(), expected_source_spans);
    }
}
