use robusta_commonmark_java::{Arena, node::Node, parser::Parser};

use crate::common::nodes::find;

#[test]
fn test_literal() {
    assert_literal("***", "***");
    assert_literal("-- -", "-- -");
    assert_literal("  __  __  __  ", "  __  __  __  ");
    assert_literal("***", "> ***");
}

#[track_caller]
fn assert_literal(expected: &str, input: &str) {
    let arena = Arena::new();
    let document = Parser::builder().build().parse(&arena, input);
    assert_eq!(find(document, Node::as_thematic_break).unwrap().get_literal(), Some(expected));
}
