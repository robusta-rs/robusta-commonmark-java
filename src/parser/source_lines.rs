use std::borrow::Cow;

use crate::node::SourceSpan;

use super::SourceLine;

/// A set of lines ([`SourceLine`]) from the input source.
#[derive(Clone, Debug, Default)]
pub struct SourceLines<'a> {
    lines: Vec<SourceLine<'a>>,
}

impl<'a> SourceLines<'a> {
    pub fn empty() -> Self {
        Self::default()
    }

    pub fn of(source_line: SourceLine<'a>) -> Self {
        Self { lines: vec![source_line] }
    }

    pub fn of_lines(source_lines: Vec<SourceLine<'a>>) -> Self {
        Self { lines: source_lines }
    }

    pub fn add_line(&mut self, source_line: SourceLine<'a>) {
        self.lines.push(source_line);
    }

    pub fn get_lines(&self) -> &[SourceLine<'a>] {
        &self.lines
    }

    pub(crate) fn into_lines(self) -> Vec<SourceLine<'a>> {
        self.lines
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub fn get_content(&self) -> Cow<'a, str> {
        if let [line] = self.lines.as_slice() {
            // Shortcut for the common case of a single line, which is a slice of the input
            return Cow::Borrowed(line.get_content());
        }
        let mut sb = String::new();
        for (i, line) in self.lines.iter().enumerate() {
            if i != 0 {
                sb.push('\n');
            }
            sb.push_str(line.get_content());
        }
        Cow::Owned(sb)
    }

    pub fn get_source_spans(&self) -> Vec<SourceSpan> {
        self.lines.iter().filter_map(|line| line.get_source_span()).collect()
    }
}
