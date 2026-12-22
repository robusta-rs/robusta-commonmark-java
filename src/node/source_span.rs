use std::fmt;

/// A source span references a snippet of text from the source input.
///
/// It has a starting position (line and column index) and a length of how many bytes it spans.
///
/// For example, this CommonMark source text:
///
/// ```markdown
/// > foo
/// ```
///
/// The [`BlockQuote`](crate::node::BlockQuote) node would have this source span: line 0, column 0, length 5.
///
/// The [`Paragraph`](crate::node::Paragraph) node inside it would have: line 0, column 2, length 3.
///
/// If a block has multiple lines, it will have a source span for each line.
///
/// Note that the column index and length are measured in UTF-8 bytes, so that they slice a line's `str`. commonmark-java
/// measures them in Java characters (UTF-16 code units).
///
/// The length is signed because commonmark-java counts a block's span on a lazy continuation line from the column the
/// block had on an earlier line, which a short line does not reach.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct SourceSpan {
    line_index: usize,
    column_index: usize,
    length: isize,
}

impl SourceSpan {
    pub fn of(line_index: usize, column_index: usize, length: isize) -> Self {
        Self { line_index, column_index, length }
    }

    /// 0-based index of line in source
    pub fn get_line_index(self) -> usize {
        self.line_index
    }

    /// 0-based index of column (byte on line) in source
    pub fn get_column_index(self) -> usize {
        self.column_index
    }

    /// Length of the span in bytes
    pub fn get_length(self) -> isize {
        self.length
    }
}

impl fmt::Display for SourceSpan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "SourceSpan{{line={}, column={}, length={}}}",
            self.line_index, self.column_index, self.length
        )
    }
}

impl fmt::Debug for SourceSpan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
