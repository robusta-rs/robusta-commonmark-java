use crate::node::Node;

use super::SourceLines;

/// Parser for inline content (text, links, emphasized text, etc).
pub trait InlineParser<'a> {
    /// Parses `lines` as inline content and appends the resulting nodes to `node` (as children).
    fn parse(&mut self, lines: SourceLines<'a>, node: &'a Node<'a>);
}
