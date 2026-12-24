use std::cell::Cell;

use crate::{node::Node, parser::beta::Position};

use super::delimiter::Delimiter;

/// Opening bracket for links (`[`), images (`![`), or links with other markers.
pub struct Bracket<'a> {
    /// The node of a marker such as `!` if present.
    pub marker_node: Option<&'a Node<'a>>,

    /// The position of the marker if present.
    pub marker_position: Option<Position>,

    /// The node of `[`.
    pub bracket_node: &'a Node<'a>,

    /// The position of `[`.
    pub bracket_position: Position,

    /// The position of the content (after the opening bracket)
    pub content_position: Position,

    /// Previous bracket.
    pub previous: Option<&'a Bracket<'a>>,

    /// Previous delimiter (emphasis, etc) before this bracket.
    pub previous_delimiter: Option<&'a Delimiter<'a>>,

    /// Whether this bracket is allowed to form a link/image (also known as "active").
    pub allowed: Cell<bool>,

    /// Whether there is an unescaped bracket (opening or closing) after this opening bracket in the text parsed so far.
    pub bracket_after: Cell<bool>,

    /// How deeply nested the most deeply nested node in the content of this bracket is, updated as nodes are added. Used
    /// to limit nesting when this bracket forms a link/image, without having to look at the content nodes (of which
    /// there can be many).
    pub content_nesting_depth: Cell<usize>,
}

impl<'a> Bracket<'a> {
    pub fn link(
        bracket_node: &'a Node<'a>,
        bracket_position: Position,
        content_position: Position,
        previous: Option<&'a Bracket<'a>>,
        previous_delimiter: Option<&'a Delimiter<'a>>,
    ) -> Self {
        Self {
            marker_node: None,
            marker_position: None,
            bracket_node,
            bracket_position,
            content_position,
            previous,
            previous_delimiter,
            allowed: Cell::new(true),
            bracket_after: Cell::new(false),
            content_nesting_depth: Cell::new(0),
        }
    }

    pub fn with_marker(
        marker_node: &'a Node<'a>,
        marker_position: Position,
        bracket_node: &'a Node<'a>,
        bracket_position: Position,
        content_position: Position,
        previous: Option<&'a Bracket<'a>>,
        previous_delimiter: Option<&'a Delimiter<'a>>,
    ) -> Self {
        Self {
            marker_node: Some(marker_node),
            marker_position: Some(marker_position),
            ..Self::link(
                bracket_node,
                bracket_position,
                content_position,
                previous,
                previous_delimiter,
            )
        }
    }
}
