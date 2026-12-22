use super::internal::{link_span_impl::LinkSpanImpl, span_impl::SpanImpl};

/// A reference to a piece of the input text, either a link or plain text.
pub enum Span {
    Link(LinkSpanImpl),
    Text(SpanImpl),
}

impl Span {
    /// Begin index (inclusive) in the original input that this link starts at
    pub fn get_begin_index(&self) -> usize {
        match self {
            Self::Link(span) => span.get_begin_index(),
            Self::Text(span) => span.get_begin_index(),
        }
    }

    /// End index (exclusive) in the original input that this link ends at; in other words, index of first character
    /// after link
    pub fn get_end_index(&self) -> usize {
        match self {
            Self::Link(span) => span.get_end_index(),
            Self::Text(span) => span.get_end_index(),
        }
    }
}
