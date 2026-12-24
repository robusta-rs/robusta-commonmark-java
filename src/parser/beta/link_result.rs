use crate::{
    internal::inline::link_result_impl::{LinkResultImpl, Type},
    node::Node,
};

use super::Position;

/// What to do with a link/image processed by [`LinkProcessor`](super::LinkProcessor).
pub struct LinkResult<'a>(pub(crate) LinkResultImpl<'a>);

impl<'a> LinkResult<'a> {
    /// Link not handled by processor.
    pub fn none() -> Option<Self> {
        None
    }

    /// Wrap the link text in a node. This is the normal behavior for links, e.g. for this:
    ///
    /// ```markdown
    /// [my *text*](destination)
    /// ```
    ///
    /// The text is `my *text*`, a text node and emphasis. The text is wrapped in a [`Link`](crate::node::Link) node,
    /// which means the text is added as child nodes to it.
    ///
    /// The link text nodes will be added to `node` as child nodes, and parsing continues from `position`.
    pub fn wrap_text_in(node: &'a Node<'a>, position: Position) -> Self {
        Self(LinkResultImpl::new(Type::Wrap, node, position))
    }

    /// Replace the link with a node. E.g. for this:
    ///
    /// ```markdown
    /// [^foo]
    /// ```
    ///
    /// The processor could decide to create a [`FootnoteReference`](crate::ext::footnotes::FootnoteReference) node
    /// instead which replaces the link.
    ///
    /// Parsing continues from `position`.
    pub fn replace_with(node: &'a Node<'a>, position: Position) -> Self {
        Self(LinkResultImpl::new(Type::Replace, node, position))
    }

    /// If a [`LinkInfo::marker`](super::LinkInfo::marker) is present, include it in processing (i.e. treat it the same
    /// way as the brackets).
    #[must_use]
    pub fn include_marker(self) -> Self {
        Self(self.0.include_marker())
    }
}
