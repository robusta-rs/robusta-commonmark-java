use crate::{internal::inline::parsed_inline_impl::ParsedInlineImpl, node::Node};

use super::Position;

/// The result of a single inline parser. Use the static methods to create instances.
pub struct ParsedInline<'a>(pub(crate) ParsedInlineImpl<'a>);

impl<'a> ParsedInline<'a> {
    pub fn none() -> Option<Self> {
        None
    }

    pub fn of(node: &'a Node<'a>, position: Position) -> Option<Self> {
        Some(Self(ParsedInlineImpl::new(node, position)))
    }
}
