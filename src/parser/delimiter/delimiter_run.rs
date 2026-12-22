use crate::node::Node;

/// A delimiter run is one or more of the same delimiter character, e.g. `***`.
pub trait DelimiterRun<'a> {
    /// Whether this can open a delimiter
    fn can_open(&self) -> bool;

    /// Whether this can close a delimiter
    fn can_close(&self) -> bool;

    /// The number of characters in this delimiter run (that are left for processing)
    fn length(&self) -> usize;

    /// The number of characters originally in this delimiter run; at the start of processing, this is the same as
    /// [`Self::length`]
    fn original_length(&self) -> usize;

    /// The innermost opening delimiter, e.g. for `***` this is the last `*`
    fn get_opener(&self) -> &'a Node<'a>;

    /// The innermost closing delimiter, e.g. for `***` this is the first `*`
    fn get_closer(&self) -> &'a Node<'a>;

    /// Get the opening delimiter nodes for the specified length of delimiters. Length must be between 1 and
    /// [`Self::length`].
    ///
    /// For example, for a delimiter run `***`, calling this with 1 would return the last `*`. Calling it with 2 would
    /// return the second last `*` and the last `*`.
    fn get_openers(&self, length: usize) -> Vec<&'a Node<'a>>;

    /// Get the closing delimiter nodes for the specified length of delimiters. Length must be between 1 and
    /// [`Self::length`].
    ///
    /// For example, for a delimiter run `***`, calling this with 1 would return the first `*`. Calling it with 2 would
    /// return the first `*` and the second `*`.
    fn get_closers(&self, length: usize) -> Vec<&'a Node<'a>>;
}
