use crate::{node::Node, parser::beta::Position};

use super::parsed_inline_impl::ParsedInlineImpl;

pub struct ParsedInline<'a>(pub ParsedInlineImpl<'a>);

impl<'a> ParsedInline<'a> {
    pub fn none() -> Option<Self> {
        None
    }

    pub fn of(node: &'a Node<'a>, position: Position) -> Option<Self> {
        Some(Self(ParsedInlineImpl::new(node, position)))
    }
}
