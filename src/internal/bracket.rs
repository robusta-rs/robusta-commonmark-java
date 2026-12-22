use std::cell::Cell;

use crate::{node::Node, parser::beta::Position};

use super::delimiter::Delimiter;

/// Opening bracket for links (`[`) or images (`![`).
pub struct Bracket<'a> {
    pub node: &'a Node<'a>,

    /// The position of the marker for the bracket (`[` or `![`)
    pub marker_position: Position,

    /// The position of the content (after the opening bracket)
    pub content_position: Position,

    /// Whether this is an image or link.
    pub image: bool,

    /// Previous bracket.
    pub previous: Option<&'a Bracket<'a>>,

    /// Previous delimiter (emphasis, etc) before this bracket.
    pub previous_delimiter: Option<&'a Delimiter<'a>>,

    /// Whether this bracket is allowed to form a link/image (also known as "active").
    pub allowed: Cell<bool>,

    /// Whether there is an unescaped bracket (opening or closing) anywhere after this opening bracket.
    pub bracket_after: Cell<bool>,
}

impl<'a> Bracket<'a> {
    pub fn link(
        node: &'a Node<'a>,
        marker_position: Position,
        content_position: Position,
        previous: Option<&'a Bracket<'a>>,
        previous_delimiter: Option<&'a Delimiter<'a>>,
    ) -> Self {
        Self {
            node,
            marker_position,
            content_position,
            image: false,
            previous,
            previous_delimiter,
            allowed: Cell::new(true),
            bracket_after: Cell::new(false),
        }
    }

    pub fn image(
        node: &'a Node<'a>,
        marker_position: Position,
        content_position: Position,
        previous: Option<&'a Bracket<'a>>,
        previous_delimiter: Option<&'a Delimiter<'a>>,
    ) -> Self {
        Self {
            image: true,
            ..Self::link(node, marker_position, content_position, previous, previous_delimiter)
        }
    }
}
