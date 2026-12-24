use super::{Node, Visitor};

/// The root block of a document, containing the top-level blocks.
#[derive(Default)]
pub struct Document;

impl Document {
    pub(crate) fn accept<'a, V: Visitor<'a> + ?Sized>(
        &'a self,
        node: &'a Node<'a>,
        visitor: &mut V,
    ) {
        visitor.visit_document(node, self);
    }
}
