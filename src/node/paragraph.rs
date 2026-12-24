use super::{Node, Visitor};

/// A paragraph block, contains inline nodes such as [`Text`](crate::node::Text).
///
/// See <https://spec.commonmark.org/0.31.2/#paragraphs>.
#[derive(Default)]
pub struct Paragraph;

impl Paragraph {
    pub(crate) fn accept<'a, V: Visitor<'a> + ?Sized>(
        &'a self,
        node: &'a Node<'a>,
        visitor: &mut V,
    ) {
        visitor.visit_paragraph(node, self);
    }
}
