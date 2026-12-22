use crate::{Arena, node::Node};

pub trait PostProcessor: Send + Sync {
    /// Returns the result of post-processing `node`, which may be `node` itself, modified.
    fn process<'a>(&self, arena: &'a Arena<'a>, node: &'a Node<'a>) -> &'a Node<'a>;
}
