use crate::node::SourceSpan;

/// A line or part of a line from the input source.
#[derive(Clone, Copy, Debug)]
pub struct SourceLine<'a> {
    content: &'a str,
    source_span: Option<SourceSpan>,
}

impl<'a> SourceLine<'a> {
    pub fn of(content: &'a str, source_span: Option<SourceSpan>) -> Self {
        Self { content, source_span }
    }

    pub fn get_content(self) -> &'a str {
        self.content
    }

    pub fn get_source_span(self) -> Option<SourceSpan> {
        self.source_span
    }

    /// # Panics
    ///
    /// If the indexes, which are byte offsets, are out of bounds or not on a character boundary.
    pub fn substring(self, begin_index: usize, end_index: usize) -> Self {
        let new_content = &self.content[begin_index..end_index];
        let new_source_span =
            self.source_span.filter(|_| begin_index != end_index).map(|source_span| {
                let column_index = source_span.get_column_index() + begin_index;
                let input_index = source_span.get_input_index() + begin_index;
                let length = end_index - begin_index;
                SourceSpan::of(source_span.get_line_index(), column_index, input_index, length)
            });
        Self::of(new_content, new_source_span)
    }
}
