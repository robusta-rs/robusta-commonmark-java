use std::borrow::Cow;

use crate::{
    internal::{bracket::Bracket, delimiter::Delimiter},
    node::{Node, NodeData},
};

/// Owns the nodes of the trees parsed into it, and the text they hold that is not a slice of the input.
///
/// Takes the place of Java's heap: dropping it frees every node.
#[derive(Default)]
pub struct Arena<'a> {
    nodes: typed_arena::Arena<Node<'a>>,
    strings: typed_arena::Arena<u8>,
    delimiters: typed_arena::Arena<Delimiter<'a>>,
    brackets: typed_arena::Arena<Bracket<'a>>,
}

impl<'a> Arena<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a node without a parent, as `new Text(literal)` does in Java.
    pub fn alloc<T: Into<NodeData<'a>>>(&'a self, data: T) -> &'a Node<'a> {
        self.nodes.alloc(Node::new(data.into()))
    }

    /// Stores a string, unless it is already borrowed for `'a`.
    pub fn alloc_str<S: Into<Cow<'a, str>>>(&'a self, string: S) -> &'a str {
        match string.into() {
            Cow::Borrowed(string) => string,
            Cow::Owned(string) => self.strings.alloc_str(&string),
        }
    }

    pub(crate) fn alloc_delimiter(&'a self, delimiter: Delimiter<'a>) -> &'a Delimiter<'a> {
        self.delimiters.alloc(delimiter)
    }

    pub(crate) fn alloc_bracket(&'a self, bracket: Bracket<'a>) -> &'a Bracket<'a> {
        self.brackets.alloc(bracket)
    }
}



