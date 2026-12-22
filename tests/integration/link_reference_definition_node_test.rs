use robusta_commonmark_java::{
    Arena,
    node::{LinkReferenceDefinition, Node},
    parser::Parser,
};

use crate::common::nodes::get_children;

#[test]
fn test_definition_without_paragraph() {
    let arena = Arena::new();
    let document = parse(&arena, "This is a paragraph with a [foo] link.\n\n[foo]: /url 'title'");
    let nodes = get_children(document);

    assert_eq!(nodes.len(), 2);
    assert!(nodes[0].as_paragraph().is_some());
    let definition = assert_def(nodes[1], "foo");

    assert_eq!(definition.get_destination(), "/url");
    assert_eq!(definition.get_title(), Some("title"));
}

#[test]
fn test_definition_with_paragraph() {
    let arena = Arena::new();
    let document = parse(&arena, "[foo]: /url\nThis is a paragraph with a [foo] link.");
    let nodes = get_children(document);

    assert_eq!(nodes.len(), 2);
    // Note that definition is not part of the paragraph, it's a sibling
    assert!(nodes[0].as_link_reference_definition().is_some());
    assert!(nodes[1].as_paragraph().is_some());
}

#[test]
fn test_multiple_definitions() {
    let arena = Arena::new();
    let document =
        parse(&arena, "This is a paragraph with a [foo] link.\n\n[foo]: /url\n[bar]: /url");
    let nodes = get_children(document);

    assert_eq!(nodes.len(), 3);
    assert!(nodes[0].as_paragraph().is_some());
    assert_def(nodes[1], "foo");
    assert_def(nodes[2], "bar");
}

#[test]
fn test_multiple_definitions_with_same_label() {
    let arena = Arena::new();
    let document =
        parse(&arena, "This is a paragraph with a [foo] link.\n\n[foo]: /url1\n[foo]: /url2");
    let nodes = get_children(document);

    assert_eq!(nodes.len(), 3);
    assert!(nodes[0].as_paragraph().is_some());
    let def1 = assert_def(nodes[1], "foo");
    assert_eq!(def1.get_destination(), "/url1");
    // When there's multiple definitions with the same label, the first one "wins", as in reference links will use
    // that. But we still want to preserve the original definitions in the document.
    let def2 = assert_def(nodes[2], "foo");
    assert_eq!(def2.get_destination(), "/url2");
}

#[test]
fn test_definition_of_replaced_block() {
    let arena = Arena::new();
    let document = parse(&arena, "[foo]: /url\nHeading\n=======");
    let nodes = get_children(document);

    assert_eq!(nodes.len(), 2);
    assert_def(nodes[0], "foo");
    assert!(nodes[1].as_heading().is_some());
}

#[test]
fn test_definition_in_list_item() {
    let arena = Arena::new();
    let document = parse(&arena, "* [foo]: /url\n  [foo]\n");
    assert!(document.get_first_child().unwrap().as_bullet_list().is_some());
    let item = document.get_first_child().unwrap().get_first_child().unwrap();
    assert!(item.as_list_item().is_some());

    let nodes = get_children(item);
    assert_eq!(nodes.len(), 2);
    assert_def(nodes[0], "foo");
    assert!(nodes[1].as_paragraph().is_some());
}

#[test]
fn test_definition_in_list_item2() {
    let arena = Arena::new();
    let document = parse(&arena, "* [foo]: /url\n* [foo]\n");
    assert!(document.get_first_child().unwrap().as_bullet_list().is_some());

    let items = get_children(document.get_first_child().unwrap());
    assert_eq!(items.len(), 2);
    let item1 = items[0];
    let item2 = items[1];

    assert!(item1.as_list_item().is_some());
    assert!(item2.as_list_item().is_some());

    assert_eq!(get_children(item1).len(), 1);
    assert_def(item1.get_first_child().unwrap(), "foo");

    assert_eq!(get_children(item2).len(), 1);
    assert!(item2.get_first_child().unwrap().as_paragraph().is_some());
}

#[test]
fn test_definition_label_case_is_preserved() {
    let arena = Arena::new();
    let document = parse(&arena, "This is a paragraph with a [foo] link.\n\n[fOo]: /url 'title'");
    let nodes = get_children(document);

    assert_eq!(nodes.len(), 2);
    assert!(nodes[0].as_paragraph().is_some());
    assert_def(nodes[1], "fOo");
}

fn parse<'a>(arena: &'a Arena<'a>, input: &'a str) -> &'a Node<'a> {
    Parser::builder().build().parse(arena, input)
}

#[track_caller]
fn assert_def<'a>(node: &'a Node<'a>, label: &str) -> &'a LinkReferenceDefinition<'a> {
    let def = node.as_link_reference_definition().unwrap();
    assert_eq!(def.get_label(), label);
    def
}
