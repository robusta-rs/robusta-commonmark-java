use crate::{node::Node, parser::beta::Position};

pub struct ParsedInlineImpl<'a> {
    node: &'a Node<'a>,
    position: Position,
}

impl<'a> ParsedInlineImpl<'a> {
    pub fn new(node: &'a Node<'a>, position: Position) -> Self {
        Self { node, position }
    }

    pub fn get_node(&self) -> &'a Node<'a> {
        self.node
    }

    pub fn get_position(&self) -> Position {
        self.position
    }
}
