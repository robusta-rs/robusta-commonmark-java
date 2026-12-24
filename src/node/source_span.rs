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
/// Note that the column index, input index and length are measured in UTF-8 bytes, so that they slice the `str` of the
/// line or the input. commonmark-java measures them in Java characters (UTF-16 code units).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct SourceSpan {
    line_index: usize,
    column_index: usize,
    input_index: usize,
    length: usize,
}

impl SourceSpan {
    pub fn of(line_index: usize, column_index: usize, input_index: usize, length: usize) -> Self {
        Self { line_index, column_index, input_index, length }
    }

    /// The input index of the span is 0.
    #[deprecated(note = "use `of` instead to also specify the input index")]
    pub fn of_line_column(line_index: usize, column_index: usize, length: usize) -> Self {
        Self::of(line_index, column_index, 0, length)
    }

    /// 0-based line index, e.g. 0 for first line, 1 for the second line, etc
    pub fn get_line_index(self) -> usize {
        self.line_index
    }

    /// 0-based index of column (byte on line) in source, e.g. 0 for the first byte of a line, 1 for the second byte, etc
    pub fn get_column_index(self) -> usize {
        self.column_index
    }

    /// 0-based index in whole input
    pub fn get_input_index(self) -> usize {
        self.input_index
    }

    /// Length of the span in bytes
    pub fn get_length(self) -> usize {
        self.length
    }

    /// # Panics
    ///
    /// If the index is out of bounds.
    #[must_use]
    pub fn sub_span(self, begin_index: usize) -> Self {
        self.sub_span_to(begin_index, self.length)
    }

    /// # Panics
    ///
    /// If the indexes are out of bounds.
    #[must_use]
    pub fn sub_span_to(self, begin_index: usize, end_index: usize) -> Self {
        let length = self.length;
        assert!(begin_index <= length, "begin_index {begin_index} must be <= length {length}");
        assert!(end_index <= length, "end_index {end_index} must be <= length {length}");
        assert!(
            begin_index <= end_index,
            "begin_index {begin_index} must be <= end_index {end_index}"
        );
        Self::of(
            self.line_index,
            self.column_index + begin_index,
            self.input_index + begin_index,
            end_index - begin_index,
        )
    }
}

impl fmt::Display for SourceSpan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "SourceSpan{{line={}, column={}, input={}, length={}}}",
            self.line_index, self.column_index, self.input_index, self.length
        )
    }
}

impl fmt::Debug for SourceSpan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
