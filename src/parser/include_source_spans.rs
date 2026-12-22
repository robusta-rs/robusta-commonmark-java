/// Whether to include [`SourceSpan`](crate::node::SourceSpan) or not while parsing, see
/// [`Builder::include_source_spans`](super::Builder::include_source_spans).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IncludeSourceSpans {
    /// Do not include source spans.
    #[default]
    None,
    /// Include source spans on block nodes.
    Blocks,
    /// Include source spans on block nodes and inline nodes.
    BlocksAndInlines,
}
