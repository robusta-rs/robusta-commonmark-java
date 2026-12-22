use robusta_commonmark_java::{Arena, node::Node, parser::Parser};

use crate::common::nodes::find;

#[test]
fn test_bullet_list_indents() {
    assert_list_item_indents("* foo", 0, 2);
    assert_list_item_indents(" * foo", 1, 3);
    assert_list_item_indents("  * foo", 2, 4);
    assert_list_item_indents("   * foo", 3, 5);

    assert_list_item_indents("*  foo", 0, 3);
    assert_list_item_indents("*   foo", 0, 4);
    assert_list_item_indents("*    foo", 0, 5);
    assert_list_item_indents(" *  foo", 1, 4);
    assert_list_item_indents("   *    foo", 3, 8);

    // The indent is relative to any containing blocks
    assert_list_item_indents("> * foo", 0, 2);
    assert_list_item_indents(">  * foo", 1, 3);
    assert_list_item_indents(">  *  foo", 1, 4);

    // Tab counts as 3 spaces here (to the next tab stop column of 4) -> content indent is 1+3
    assert_list_item_indents("*\tfoo", 0, 4);

    // Empty list, content indent is expected to be 2
    assert_list_item_indents("-\n", 0, 2);
}

#[test]
fn test_ordered_list_indents() {
    assert_list_item_indents("1. foo", 0, 3);
    assert_list_item_indents(" 1. foo", 1, 4);
    assert_list_item_indents("  1. foo", 2, 5);
    assert_list_item_indents("   1. foo", 3, 6);

    assert_list_item_indents("1.  foo", 0, 4);
    assert_list_item_indents("1.   foo", 0, 5);
    assert_list_item_indents("1.    foo", 0, 6);
    assert_list_item_indents(" 1.  foo", 1, 5);
    assert_list_item_indents("  1.    foo", 2, 8);

    assert_list_item_indents("> 1. foo", 0, 3);
    assert_list_item_indents(">  1. foo", 1, 4);
    assert_list_item_indents(">  1.  foo", 1, 5);

    assert_list_item_indents("1.\tfoo", 0, 4);
}

#[track_caller]
fn assert_list_item_indents(
    input: &str,
    expected_marker_indent: usize,
    expected_content_indent: usize,
) {
    let arena = Arena::new();
    let doc = Parser::builder().build().parse(&arena, input);
    let list_item = find(doc, Node::as_list_item).unwrap();
    assert_eq!(list_item.get_marker_indent(), Some(expected_marker_indent));
    assert_eq!(list_item.get_content_indent(), Some(expected_content_indent));
}
