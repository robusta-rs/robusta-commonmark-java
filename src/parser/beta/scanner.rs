use crate::{
    parser::{SourceLine, SourceLines},
    text::CharMatcher,
};

use super::Position;

/// A cursor over source lines for parsing inline content.
///
/// Lines are scanned as one sequence of characters with a `\n` yielded between lines but not after the last line. It moves
/// and counts by whole characters, where commonmark-java's does by UTF-16 code units.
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
    /// in the beginning of parsing). It is not a searchable source character: [`Self::find`] and [`Self::find_prev`] skip
    /// it instead of matching it.
    pub const END: char = '\0';

    fn new(lines: Vec<SourceLine<'a>>, line_index: usize, index: usize) -> Self {
        let mut scanner = Self { lines, line_index, index, line: "" };
        if !scanner.lines.is_empty() {
            scanner.check_position(line_index, index);
            scanner.line = scanner.lines[line_index].get_content();
        }
        scanner
    }

    /// Create a scanner positioned at the beginning of `lines`.
    pub fn of(lines: SourceLines<'a>) -> Self {
        Self::new(lines.into_lines(), 0, 0)
    }

    /// Return the character at the current position without advancing: `\n` at the end of a line that is not the last one,
    /// or [`Self::END`] at the end of input.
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

    /// Return the character before the current position without moving: `\n` at the beginning of a line that is not the
    /// first one, or [`Self::END`] at the beginning of input.
    pub fn peek_previous_code_point(&self) -> char {
        if self.index > 0 {
            self.line[..self.index].chars().next_back().unwrap_or(Self::END)
        } else if self.line_index > 0 {
            '\n'
        } else {
            Self::END
        }
    }

    /// Whether there is a character at the current position (including a `\n` between lines).
    pub fn has_next(&self) -> bool {
        // No newline at end of last line
        self.index < self.line.len() || self.line_index + 1 < self.lines.len()
    }

    /// Advance by one character, moving to the next line after the `\n` between lines.
    pub fn next(&mut self) {
        if self.index < self.line.len() {
            self.index += self.peek().len_utf8();
        } else {
            self.line_index += 1;
            self.line = self.lines.get(self.line_index).map_or("", |line| line.get_content());
            self.index = 0;
        }
    }

    // Move back by one character, reversing `next`. From index zero the position moves to the previous line's length (the
    // newline between lines). At the beginning of the input, including an empty input, the position is left unchanged.
    fn prev(&mut self) {
        if self.index > 0 {
            self.index -= self.peek_previous_code_point().len_utf8();
        } else if self.line_index > 0 {
            self.line_index -= 1;
            // Can still be past the end (after `next` at the end of input), same representation as in `next`
            self.line = self.lines.get(self.line_index).map_or("", |line| line.get_content());
            self.index = self.line.len();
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

    /// Advance past consecutive occurrences of `c` (including a newline) and return how many there were.
    pub fn match_multiple(&mut self, c: char) -> usize {
        let mut count = 0;
        while self.peek() == c {
            count += 1;
            self.next();
        }
        count
    }

    /// Advance past consecutive characters that match, and return how many there were. The matcher also gets the `\n`
    /// between lines, and [`Self::END`] at the end of input.
    pub fn match_<M: CharMatcher>(&mut self, matcher: &M) -> usize {
        let mut count = 0;
        while matcher.matches(self.peek()) {
            count += 1;
            self.next();
        }
        count
    }

    /// Advance past consecutive whitespace characters (space, tab, newline, line tabulation, form feed and carriage
    /// return) and return how many there were.
    pub fn whitespace(&mut self) -> usize {
        let mut count = 0;
        while matches!(self.peek(), ' ' | '\t' | '\n' | '\x0B' | '\x0C' | '\r') {
            count += 1;
            self.next();
        }
        count
    }

    /// Find the next occurrence of `c` (including a newline) at or after the current position.
    ///
    /// If found, the scanner is left at the match, and the number of characters moved forward is returned. Otherwise it is
    /// left at the end of input. [`Self::END`] is never matched.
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

    /// As [`Self::find`], for the next character that matches. [`Self::END`] is not passed to the matcher.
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

    /// Find the nearest occurrence of `c` (including a newline) at or before the current position and at or after `bound`.
    ///
    /// If found, the scanner is left at the match, and the number of characters moved backward is returned: 0 if the
    /// current character matches, and 1 from the end of input if the last character does. Otherwise it is left at `bound`.
    /// [`Self::END`] is skipped and never matches.
    ///
    /// # Panics
    ///
    /// If `bound` is after the current position, or of another scanner and out of range for this one.
    pub fn find_prev(&mut self, c: char, bound: Position) -> Option<usize> {
        self.find_prev_by(|cur| cur == c, bound)
    }

    /// As [`Self::find_prev`], for the nearest character that matches. [`Self::END`] is not passed to the matcher.
    ///
    /// # Panics
    ///
    /// If `bound` is after the current position, or of another scanner and out of range for this one.
    pub fn find_prev_matcher<M: CharMatcher>(
        &mut self,
        matcher: &M,
        bound: Position,
    ) -> Option<usize> {
        self.find_prev_by(|cur| matcher.matches(cur), bound)
    }

    fn find_prev_by<F: Fn(char) -> bool>(&mut self, matches: F, bound: Position) -> Option<usize> {
        self.check_lower_bound(bound);
        let mut count = 0;
        loop {
            let cur = self.peek();
            if cur != Self::END && matches(cur) {
                return Some(count);
            }
            if self.position() <= bound {
                return None;
            }
            self.prev();
            count += 1;
        }
    }

    // Don't expose the int index, because it would be good if we could switch input to a List<String> of lines later
    // instead of one contiguous String.
    /// The current position, for use with [`Self::set_position`], [`Self::get_source`] and [`Self::find_prev`].
    pub fn position(&self) -> Position {
        Position::new(self.line_index, self.index)
    }

    /// Move to a position previously returned by [`Self::position`] on this scanner.
    ///
    /// # Panics
    ///
    /// If the position is of another scanner and out of range for this one.
    pub fn set_position(&mut self, position: Position) {
        self.check_position(position.line_index, position.index);
        self.line_index = position.line_index;
        self.index = position.index;
        self.line = self.lines[self.line_index].get_content();
    }

    /// Get the source between two positions of this scanner, `begin` inclusive and `end` exclusive, with its source spans if
    /// available. A `\n` between lines is represented by splitting into separate lines.
    ///
    /// # Panics
    ///
    /// If the positions are of another scanner and out of range for this one.
    pub fn get_source(&self, begin: Position, end: Position) -> SourceLines<'a> {
        if begin.line_index == end.line_index {
            // Shortcut for common case of text from a single line
            let line = self.lines[begin.line_index];
            let new_content = &line.get_content()[begin.index..end.index];
            let new_source_span = line.get_source_span().map(|source_span| {
                // The content can be longer than the span when it starts with the rest of a tab, expanded to spaces. In
                // Java, an index past the end of the span throws.
                let length = source_span.get_length();
                source_span.sub_span_to(begin.index.min(length), end.index.min(length))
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

    fn check_lower_bound(&self, position: Position) {
        // Empty input has no lines; its only position is the beginning.
        if self.lines.is_empty() {
            assert!(
                position == Position::new(0, 0),
                "Line index {} index {} out of range, number of lines: 0",
                position.line_index,
                position.index
            );
        } else {
            self.check_position(position.line_index, position.index);
        }
        assert!(
            position <= self.position(),
            "Bound line {} index {} is after the current position line {} index {}",
            position.line_index,
            position.index,
            self.line_index,
            self.index
        );
    }
}

#[cfg(test)]
mod tests {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use crate::{
        node::SourceSpan,
        parser::{SourceLine, SourceLines},
        text::CharMatcher,
    };

    use super::{Position, Scanner};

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
                SourceLine::of("ab", Some(SourceSpan::of(10, 3, 13, 2))),
                SourceLine::of("cde", Some(SourceSpan::of(11, 4, 20, 3))),
            ],
            0,
            0,
        );

        let start = scanner.position();

        scanner.next();
        assert_source_lines(
            &scanner.get_source(start, scanner.position()),
            "a",
            &[SourceSpan::of(10, 3, 13, 1)],
        );

        let after_a = scanner.position();

        scanner.next();
        assert_source_lines(
            &scanner.get_source(start, scanner.position()),
            "ab",
            &[SourceSpan::of(10, 3, 13, 2)],
        );

        let after_b = scanner.position();

        scanner.next();
        assert_source_lines(
            &scanner.get_source(start, scanner.position()),
            "ab\n",
            &[SourceSpan::of(10, 3, 13, 2)],
        );

        scanner.next();
        assert_source_lines(
            &scanner.get_source(start, scanner.position()),
            "ab\nc",
            &[SourceSpan::of(10, 3, 13, 2), SourceSpan::of(11, 4, 20, 1)],
        );

        scanner.next();
        assert_source_lines(
            &scanner.get_source(start, scanner.position()),
            "ab\ncd",
            &[SourceSpan::of(10, 3, 13, 2), SourceSpan::of(11, 4, 20, 2)],
        );

        scanner.next();
        assert_source_lines(
            &scanner.get_source(start, scanner.position()),
            "ab\ncde",
            &[SourceSpan::of(10, 3, 13, 2), SourceSpan::of(11, 4, 20, 3)],
        );

        assert_source_lines(
            &scanner.get_source(after_a, scanner.position()),
            "b\ncde",
            &[SourceSpan::of(10, 4, 14, 1), SourceSpan::of(11, 4, 20, 3)],
        );

        assert_source_lines(
            &scanner.get_source(after_b, scanner.position()),
            "\ncde",
            &[SourceSpan::of(11, 4, 20, 3)],
        );
    }

    #[test]
    fn test_find_prev_single_steps() {
        let mut scanner = scanner_of(&["abc"]);
        let start = scanner.position();
        scanner.next();
        let b = scanner.position();
        scanner.next();
        let c = scanner.position();
        scanner.next();
        let eof = scanner.position();
        assert_eq!(scanner.peek(), '\0');
        assert!(!scanner.has_next());

        assert_eq!(scanner.find_prev('c', start), Some(1));
        assert_eq!(scanner.position(), c);
        assert_eq!(scanner.find_prev('b', start), Some(1));
        assert_eq!(scanner.position(), b);
        assert_eq!(scanner.find_prev('a', start), Some(1));
        assert_eq!(scanner.position(), start);

        // A miss at the beginning stays there.
        assert_eq!(scanner.find_prev('z', start), None);
        assert_eq!(scanner.position(), start);
        assert_eq!(scanner.peek(), 'a');

        // Stepping back from the end and forward again returns to the end.
        scanner.set_position(eof);
        assert_eq!(scanner.find_prev('c', start), Some(1));
        scanner.next();
        assert_eq!(scanner.position(), eof);
        assert_eq!(scanner.peek(), '\0');

        let mut empty_line = scanner_of(&[""]);
        let empty_line_pos = empty_line.position();
        assert_eq!(empty_line.peek(), '\0');
        assert!(!empty_line.has_next());
        assert_eq!(empty_line.find_prev_matcher(&Matching(|_| true), empty_line_pos), None);
        assert_eq!(empty_line.position(), empty_line_pos);
        assert_eq!(empty_line.peek(), '\0');
    }

    #[test]
    fn test_find_prev_across_lines() {
        let mut scanner = scanner_of(&["ab", "c"]);
        let start = scanner.position();
        scanner.next();
        scanner.next();
        let newline = scanner.position();
        assert_eq!(scanner.peek(), '\n');
        scanner.next();
        scanner.next();
        assert_eq!(scanner.peek(), '\0');
        assert!(!scanner.has_next());

        assert_eq!(scanner.find_prev('c', start), Some(1));
        assert_eq!(scanner.find_prev('\n', start), Some(1));
        assert_eq!(scanner.position(), newline);
        assert_eq!(scanner.find_prev('b', start), Some(1));
        assert_eq!(scanner.peek(), 'b');
        scanner.next();
        assert_eq!(scanner.position(), newline);
        assert_eq!(scanner.find_prev('a', start), Some(2));
        assert_eq!(scanner.position(), start);
        assert_eq!(scanner.find_prev('z', start), None);
        assert_eq!(scanner.position(), start);

        // Unequal lengths: cached line content/length must follow the line we step onto.
        let mut uneven = scanner_of(&["a", "bbb"]);
        let uneven_start = uneven.position();
        uneven.next();
        uneven.next();
        assert_eq!(uneven.peek(), 'b');
        assert_eq!(uneven.find_prev('\n', uneven_start), Some(1));
        assert_eq!(uneven.find_prev('a', uneven_start), Some(1));
        uneven.next();
        assert_eq!(uneven.peek(), '\n');
        uneven.next();
        uneven.next();
        uneven.next();
        uneven.next();
        assert_eq!(uneven.peek(), '\0');
        assert_eq!(uneven.find_prev('b', uneven_start), Some(1));
        assert_eq!(uneven.peek(), 'b');

        // Consecutive empty lines, including an empty final line: no newline after the last line.
        let mut blanks = scanner_of(&["", "", ""]);
        let blanks_start = blanks.position();
        assert_eq!(blanks.peek(), '\n');
        blanks.next();
        let second_newline = blanks.position();
        assert_eq!(blanks.peek(), '\n');
        blanks.next();
        let blanks_eof = blanks.position();
        assert_eq!(blanks.peek(), '\0');
        assert!(!blanks.has_next());
        assert_eq!(blanks.find_prev('\n', blanks_start), Some(1));
        assert_eq!(blanks.position(), second_newline);
        blanks.set_position(blanks_eof);
        assert_eq!(blanks.find_prev('x', blanks_start), None);
        assert_eq!(blanks.position(), blanks_start);
        assert_eq!(blanks.peek(), '\n');
        blanks.next();
        blanks.next();
        assert_eq!(blanks.peek(), '\0');

        // Empty final line steps back onto the preceding newline, not a made-up terminal one.
        let mut trailing_blank = scanner_of(&["a", ""]);
        let trailing_start = trailing_blank.position();
        trailing_blank.next();
        let preceding_newline = trailing_blank.position();
        assert_eq!(trailing_blank.peek(), '\n');
        trailing_blank.next();
        assert_eq!(trailing_blank.peek(), '\0');
        assert!(!trailing_blank.has_next());
        assert_eq!(trailing_blank.find_prev_matcher(&Matching(|_| true), trailing_start), Some(1));
        assert_eq!(trailing_blank.position(), preceding_newline);
        assert_eq!(trailing_blank.peek(), '\n');
        trailing_blank.next();
        assert_eq!(trailing_blank.peek(), '\0');
        assert_eq!(trailing_blank.find_prev('a', trailing_start), Some(2));
        assert_eq!(trailing_blank.position(), trailing_start);
        assert_eq!(trailing_blank.peek(), 'a');
    }

    #[test]
    fn test_find_prev() {
        let mut scanner = scanner_of(&["abXcdX"]);
        let start = scanner.position();
        assert_eq!(scanner.find_prev('a', start), Some(0));
        assert_eq!(scanner.position(), start);
        assert_eq!(scanner.find_prev_matcher(&Matching(|c| c == 'a'), start), Some(0));
        assert_eq!(scanner.position(), start);

        scanner.next();
        scanner.next();
        let first_x = scanner.position();
        assert_eq!(scanner.peek(), 'X');
        assert_eq!(scanner.find_prev('X', start), Some(0));
        assert_eq!(scanner.position(), first_x);

        scanner.next();
        scanner.next();
        // Between the two matches: the nearer (earlier) X, not one after the cursor.
        assert_eq!(scanner.peek(), 'd');
        assert_eq!(scanner.find_prev('X', start), Some(2));
        assert_eq!(scanner.position(), first_x);

        scanner.next();
        scanner.next();
        scanner.next();
        let second_x = scanner.position();
        assert_eq!(scanner.peek(), 'X');
        scanner.next();
        assert_eq!(scanner.peek(), '\0');
        // Match immediately before EOF counts the step off the sentinel.
        assert_eq!(scanner.find_prev('X', start), Some(1));
        assert_eq!(scanner.position(), second_x);
        assert_eq!(scanner.peek(), 'X');

        scanner.next();
        assert_eq!(scanner.find_prev_matcher(&Matching(|c| c == 'X'), start), Some(1));
        assert_eq!(scanner.position(), second_x);

        assert_eq!(scanner.find_prev('z', start), None);
        assert_eq!(scanner.position(), start);
        assert_eq!(scanner.peek(), 'a');

        scanner.set_position(second_x);
        scanner.next();
        assert_eq!(scanner.find_prev(Scanner::END, start), None);
        assert_eq!(scanner.position(), start);
        scanner.set_position(second_x);
        scanner.next();
        assert_eq!(scanner.find_prev_matcher(&Matching(|c| c == Scanner::END), start), None);
        assert_eq!(scanner.position(), start);

        let any = Matching(|_| true);
        scanner.set_position(second_x);
        assert_eq!(scanner.find_prev_matcher(&any, start), Some(0));
        assert_eq!(scanner.position(), second_x);
        scanner.next();
        assert_eq!(scanner.find_prev_matcher(&any, start), Some(1));
        assert_eq!(scanner.position(), second_x);
        assert_eq!(scanner.peek(), 'X');

        let mut lines = scanner_of(&["ab", "c"]);
        let lines_start = lines.position();
        lines.next();
        lines.next();
        let newline = lines.position();
        lines.next();
        lines.next();
        assert_eq!(lines.peek(), '\0');
        assert_eq!(lines.find_prev('\n', lines_start), Some(2));
        assert_eq!(lines.position(), newline);
        assert_eq!(lines.peek(), '\n');
        assert_eq!(lines.find_prev_matcher(&Matching(|c| c == '\n'), lines_start), Some(0));
        assert_eq!(lines.position(), newline);

        let mut empty = scanner_of(&[]);
        let empty_pos = empty.position();
        assert_eq!(empty.find_prev('a', empty_pos), None);
        assert_eq!(empty.find_prev(Scanner::END, empty_pos), None);
        assert_eq!(empty.find_prev_matcher(&any, empty_pos), None);
        assert_eq!(empty.find_prev_matcher(&Matching(|c| c == Scanner::END), empty_pos), None);
        assert_eq!(empty.position(), empty_pos);
        assert_eq!(empty.peek(), '\0');

        let mut text = scanner_of(&["a"]);
        let text_start = text.position();
        text.next();
        assert_eq!(text.find_prev_matcher(&any, text_start), Some(1));
        assert_eq!(text.peek(), 'a');
    }

    #[test]
    fn test_find_prev_bounds() {
        let mut scanner = scanner_of(&["aXbYc"]);
        let start = scanner.position();
        scanner.next();
        let x = scanner.position();
        scanner.next();
        scanner.next();
        let y = scanner.position();
        scanner.next();
        scanner.next();
        let eof = scanner.position();
        assert_eq!(scanner.peek(), '\0');

        // Inclusive bound on the same line, including a match sitting on the bound.
        assert_eq!(scanner.find_prev('Y', x), Some(2));
        assert_eq!(scanner.position(), y);
        scanner.set_position(eof);
        assert_eq!(scanner.find_prev('Y', y), Some(2));
        assert_eq!(scanner.position(), y);
        assert_eq!(scanner.peek(), 'Y');

        // A match before the bound is excluded; a miss stays on the bound.
        scanner.set_position(eof);
        assert_eq!(scanner.find_prev('X', y), None);
        assert_eq!(scanner.position(), y);
        assert_eq!(scanner.peek(), 'Y');
        scanner.set_position(eof);
        assert_eq!(scanner.find_prev('z', y), None);
        assert_eq!(scanner.position(), y);

        // Start and bound are the same position: only that character is checked.
        assert_eq!(scanner.find_prev('Y', y), Some(0));
        assert_eq!(scanner.position(), y);
        assert_eq!(scanner.find_prev('X', y), None);
        assert_eq!(scanner.position(), y);
        scanner.set_position(eof);
        assert_eq!(scanner.find_prev('c', eof), None);
        assert_eq!(scanner.position(), eof);
        assert_eq!(scanner.peek(), '\0');

        scanner.set_position(eof);
        assert_eq!(scanner.find_prev_matcher(&Matching(|c| c == 'Y'), x), Some(2));
        assert_eq!(scanner.position(), y);
        scanner.set_position(eof);
        assert_eq!(scanner.find_prev_matcher(&Matching(|c| c == 'X'), y), None);
        assert_eq!(scanner.position(), y);
        assert_eq!(scanner.find_prev_matcher(&Matching(|c| c == 'Y'), y), Some(0));

        // Across lines the bound is still inclusive and stops the search.
        let mut lines = scanner_of(&["aXb", "cYd"]);
        let line_start = lines.position();
        lines.next();
        let line_x = lines.position();
        lines.next();
        lines.next();
        let newline = lines.position();
        assert_eq!(lines.peek(), '\n');
        lines.next();
        let second_start = lines.position();
        lines.next();
        let line_y = lines.position();
        lines.next();
        lines.next();
        let lines_eof = lines.position();

        assert_eq!(lines.find_prev('Y', newline), Some(2));
        assert_eq!(lines.position(), line_y);
        lines.set_position(lines_eof);
        assert_eq!(lines.find_prev('\n', line_start), Some(4));
        assert_eq!(lines.position(), newline);
        assert_eq!(lines.peek(), '\n');

        lines.set_position(lines_eof);
        assert_eq!(lines.find_prev('X', newline), None);
        assert_eq!(lines.position(), newline);
        assert_eq!(lines.peek(), '\n');
        lines.set_position(lines_eof);
        assert_eq!(lines.find_prev('a', second_start), None);
        assert_eq!(lines.position(), second_start);

        lines.set_position(lines_eof);
        assert_eq!(lines.find_prev('a', line_start), Some(7));
        assert_eq!(lines.position(), line_start);
        lines.set_position(lines_eof);
        assert_eq!(lines.find_prev_matcher(&Matching(|c| c == '\n'), newline), Some(4));
        assert_eq!(lines.position(), newline);
        lines.set_position(lines_eof);
        assert_eq!(lines.find_prev_matcher(&Matching(|c| c == 'X'), second_start), None);
        assert_eq!(lines.position(), second_start);

        // Future and out-of-range bounds panic before the cursor moves.
        lines.set_position(line_x);
        assert_eq!(lines.peek(), 'X');
        assert_panics(&mut lines, |scanner| scanner.find_prev('a', line_y));
        assert_panics(&mut lines, |scanner| {
            scanner.find_prev_matcher(&Matching(|_| true), lines_eof)
        });
        assert_panics(&mut lines, |scanner| scanner.find_prev('a', Position::new(0, 4)));
        assert_panics(&mut lines, |scanner| scanner.find_prev('a', Position::new(2, 0)));
        assert_eq!(lines.position(), line_x);
        assert_eq!(lines.peek(), 'X');

        let mut empty = scanner_of(&[]);
        let origin = empty.position();
        assert_eq!(empty.find_prev('x', origin), None);
        assert_eq!(empty.find_prev_matcher(&Matching(|_| true), origin), None);
        assert_eq!(empty.find_prev(Scanner::END, origin), None);
        assert_eq!(empty.position(), origin);
        assert_panics(&mut empty, |scanner| scanner.find_prev('x', Position::new(0, 1)));
        assert_panics(&mut empty, |scanner| {
            scanner.find_prev_matcher(&Matching(|_| true), Position::new(1, 0))
        });
        assert_eq!(empty.position(), origin);
        assert_eq!(empty.peek(), '\0');

        // Same-line bound equal to the start still accepts the character there.
        scanner.set_position(start);
        assert_eq!(scanner.find_prev('a', start), Some(0));
        assert_eq!(scanner.position(), start);
    }

    #[test]
    fn test_character_movement() {
        let mut scanner = scanner_of(&["A\u{1F60A}Z"]);
        let start = scanner.position();
        assert_eq!(scanner.peek(), 'A');
        assert_eq!(scanner.peek_previous_code_point(), '\0');

        scanner.next();
        assert_eq!(scanner.peek(), '\u{1F60A}');
        assert_eq!(scanner.peek_code_point(), '\u{1F60A}');
        assert_eq!(scanner.peek_previous_code_point(), 'A');
        let emoji = scanner.position();

        scanner.next();
        assert_eq!(scanner.peek(), 'Z');
        assert_eq!(scanner.peek_previous_code_point(), '\u{1F60A}');
        scanner.next();
        assert!(!scanner.has_next());
        assert_eq!(scanner.peek(), '\0');
        assert_eq!(scanner.peek_code_point(), '\0');
        assert_eq!(scanner.peek_previous_code_point(), 'Z');
        let eof = scanner.position();

        assert_eq!(scanner.find_prev('Z', start), Some(1));
        assert_eq!(scanner.peek(), 'Z');
        assert_eq!(scanner.find_prev('\u{1F60A}', start), Some(1));
        assert_eq!(scanner.position(), emoji);
        assert_eq!(scanner.peek_previous_code_point(), 'A');

        scanner.set_position(eof);
        assert_eq!(scanner.find_prev('\u{1F60A}', emoji), Some(2));
        assert_eq!(scanner.position(), emoji);
        scanner.set_position(eof);
        assert_eq!(scanner.find_prev('A', emoji), None);
        assert_eq!(scanner.position(), emoji);
        scanner.set_position(eof);
        assert_eq!(scanner.find_prev('A', start), Some(3));
    }

    #[test]
    fn test_find_prev_after_next_at_end() {
        let mut scanner = scanner_of(&["ab"]);
        let start = scanner.position();
        for _ in 0..4 {
            scanner.next();
        }
        assert_eq!(scanner.find_prev('b', start), Some(3));
        assert_eq!(scanner.peek(), 'b');
    }

    #[test]
    fn test_find_prev_source() {
        let mut scanner = Scanner::new(
            vec![
                SourceLine::of("ab", Some(SourceSpan::of(10, 3, 13, 2))),
                SourceLine::of("cde", Some(SourceSpan::of(11, 4, 20, 3))),
            ],
            0,
            0,
        );
        let start = scanner.position();
        while scanner.has_next() {
            scanner.next();
        }
        let end = scanner.position();
        assert_eq!(scanner.peek(), '\0');
        assert_eq!(scanner.find_prev('b', start), Some(5));
        assert_eq!(scanner.peek(), 'b');
        assert_source_lines(
            &scanner.get_source(scanner.position(), end),
            "b\ncde",
            &[SourceSpan::of(10, 4, 14, 1), SourceSpan::of(11, 4, 20, 3)],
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

    struct Matching(fn(char) -> bool);

    impl CharMatcher for Matching {
        fn matches(&self, c: char) -> bool {
            (self.0)(c)
        }
    }

    fn scanner_of(lines: &[&'static str]) -> Scanner<'static> {
        Scanner::of(SourceLines::of_lines(
            lines.iter().map(|line| SourceLine::of(line, None)).collect(),
        ))
    }

    #[track_caller]
    fn assert_panics<F: FnOnce(&mut Scanner<'static>) -> Option<usize>>(
        scanner: &mut Scanner<'static>,
        f: F,
    ) {
        assert!(catch_unwind(AssertUnwindSafe(|| f(scanner))).is_err());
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
