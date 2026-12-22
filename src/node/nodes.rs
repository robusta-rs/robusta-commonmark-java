use super::Node;

/// Utility class for working with multiple [`Node`]s.
pub struct Nodes;

impl Nodes {
    /// The nodes between (not including) start and end.
    pub fn between<'a>(start: &Node<'a>, end: &'a Node<'a>) -> NodeIterator<'a> {
        NodeIterator { node: start.get_next(), end }
    }
}

pub struct NodeIterator<'a> {
    node: Option<&'a Node<'a>>,
    end: &'a Node<'a>,
}

impl<'a> Iterator for NodeIterator<'a> {
    type Item = &'a Node<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let result = self.node.filter(|node| *node != self.end)?;
        self.node = result.get_next();
        Some(result)
    }
}
