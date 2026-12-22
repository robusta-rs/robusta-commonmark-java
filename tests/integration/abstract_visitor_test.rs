use robusta_commonmark_java::{
    Arena,
    node::{AbstractVisitor, Code, Node, Paragraph, Text},
};

struct ReplacingVisitor<'a> {
    arena: &'a Arena<'a>,
}

impl<'a> AbstractVisitor<'a> for ReplacingVisitor<'a> {
    fn visit_text(&mut self, node: &'a Node<'a>, text: &'a Text<'a>) {
        node.insert_after(self.arena.alloc(Code::new(text.get_literal())));
        node.unlink();
    }
}

#[test]
fn replacing_node_in_visitor_should_not_destroy_visit_order() {
    let arena = Arena::new();
    let paragraph = arena.alloc(Paragraph);
    paragraph.append_child(arena.alloc(Text::new("foo")));
    paragraph.append_child(arena.alloc(Text::new("bar")));

    paragraph.accept(&mut ReplacingVisitor { arena: &arena });

    let first = paragraph.get_first_child().unwrap();
    let second = first.get_next().unwrap();
    assert_code("foo", first);
    assert_code("bar", second);
    assert!(second.get_next().is_none());
    assert_code("bar", paragraph.get_last_child().unwrap());
}

#[track_caller]
fn assert_code(expected_literal: &str, node: &Node) {
    assert_eq!(node.as_code().map(Code::get_literal), Some(expected_literal));
}
