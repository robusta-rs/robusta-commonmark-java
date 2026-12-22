use robusta_commonmark_java::{
    Arena,
    node::{AbstractVisitor, Node, Text},
    parser::Parser,
};

#[test]
fn visitor() {
    let arena = Arena::new();
    let node = Parser::builder().build().parse(&arena, "Example\n=======\n\nSome more text");
    let mut visitor = WordCountVisitor::default();
    node.accept(&mut visitor);
    assert_eq!(visitor.word_count, 4);
}

#[derive(Default)]
struct WordCountVisitor {
    word_count: usize,
}

impl<'a> AbstractVisitor<'a> for WordCountVisitor {
    fn visit_text(&mut self, node: &'a Node<'a>, text: &'a Text<'a>) {
        // This is called for all Text nodes. Override other visit methods for other node types.

        // Count words (this is just an example, don't actually do it this way for various reasons).
        self.word_count += text.get_literal().split_whitespace().count();

        // Descend into children (could be omitted in this case because Text nodes don't have children).
        self.visit_children(node);
    }
}
