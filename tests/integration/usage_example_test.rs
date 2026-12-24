use robusta_commonmark_java::{
    Arena,
    node::{AbstractVisitor, Node, Text},
    parser::{IncludeSourceSpans, Parser},
};

#[test]
fn visitor() {
    let arena = Arena::new();
    let node = Parser::builder().build().parse(&arena, "Example\n=======\n\nSome more text");
    let mut visitor = WordCountVisitor::default();
    node.accept(&mut visitor);
    assert_eq!(visitor.word_count, 4);
}

#[test]
fn source_positions() {
    let parser =
        Parser::builder().include_source_spans(IncludeSourceSpans::BlocksAndInlines).build();

    let source = "foo\n\nbar *baz*";
    let arena = Arena::new();
    let doc = parser.parse(&arena, source);
    let emphasis = doc.get_last_child().and_then(Node::get_last_child).unwrap();
    let s = emphasis.get_source_spans()[0];
    assert_eq!(s.get_line_index(), 2);
    assert_eq!(s.get_column_index(), 4);
    assert_eq!(s.get_input_index(), 9);
    assert_eq!(s.get_length(), 5);
    assert_eq!(&source[s.get_input_index()..s.get_input_index() + s.get_length()], "*baz*");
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
