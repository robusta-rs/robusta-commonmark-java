use super::link_span_impl::LinkSpanImpl;

pub trait Scanner {
    /// Returns the matched link, or `None` if no link matched.
    ///
    /// - `input`: input text
    /// - `trigger_index`: the index at which the trigger character for this scanner was
    /// - `rewind_index`: the index that can maximally be rewound to (either the very first character of the input or the
    ///   character after the last matched link)
    fn scan(&self, input: &str, trigger_index: usize, rewind_index: usize) -> Option<LinkSpanImpl>;
}
