use super::{Node, SourceSpan};

/// A list of source spans that can be added to. Takes care of merging adjacent source spans.
#[derive(Default)]
pub struct SourceSpans {
    source_spans: Vec<SourceSpan>,
}

impl SourceSpans {
    pub fn empty() -> Self {
        Self::default()
    }

    pub fn get_source_spans(self) -> Vec<SourceSpan> {
        self.source_spans
    }

    pub fn add_all_from<'a, I: IntoIterator<Item = &'a Node<'a>>>(&mut self, nodes: I) {
        for node in nodes {
            self.add_all(&node.get_source_spans());
        }
    }

    pub fn add_all(&mut self, other: &[SourceSpan]) {
        let Some(b) = other.first() else {
            return;
        };

        if let Some(a) = self.source_spans.last_mut()
            && a.get_line_index() == b.get_line_index()
            && a.get_column_index().checked_add_signed(a.get_length()) == Some(b.get_column_index())
        {
            *a = SourceSpan::of(
                a.get_line_index(),
                a.get_column_index(),
                a.get_length() + b.get_length(),
            );
            self.source_spans.extend_from_slice(&other[1..]);
        } else {
            self.source_spans.extend_from_slice(other);
        }
    }
}
