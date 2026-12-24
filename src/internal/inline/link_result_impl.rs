use crate::{node::Node, parser::beta::Position};

pub struct LinkResultImpl<'a> {
    r#type: Type,
    node: &'a Node<'a>,
    position: Position,

    include_marker: bool,
}

impl<'a> LinkResultImpl<'a> {
    pub fn include_marker(mut self) -> Self {
        self.include_marker = true;
        self
    }

    pub fn new(r#type: Type, node: &'a Node<'a>, position: Position) -> Self {
        Self { r#type, node, position, include_marker: false }
    }

    pub fn get_type(&self) -> Type {
        self.r#type
    }

    pub fn get_node(&self) -> &'a Node<'a> {
        self.node
    }

    pub fn get_position(&self) -> Position {
        self.position
    }

    pub fn is_include_marker(&self) -> bool {
        self.include_marker
    }
}

#[derive(Clone, Copy)]
pub enum Type {
    Wrap,
    Replace,
}
