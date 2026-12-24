use robusta_commonmark_java::{Arena, parser::Parser};

use crate::common::nodes::find;

#[test]
fn link_marker_should_not_be_included_by_default() {
    // If a link marker is registered but is not processed, the built-in link processor shouldn't consume it.
    // And I think by default, other processors shouldn't consume it either (by accident).
    // So requiring processors to opt into including the marker is better than requiring them to opt out,
    // because processors that look for a marker already need to write some code to deal with the marker anyway,
    // and will have tests ensuring that the marker is part of the parsed node, not the text.
    let arena = Arena::new();
    let parser = Parser::builder().link_marker('^').build();
    let doc = parser.parse(&arena, "^[test](url)");
    let link = find(doc, |node| node.as_link().map(|_| node)).unwrap();
    assert_eq!(link.as_link().unwrap().get_destination(), "url");
    assert_eq!(link.get_previous().unwrap().as_text().unwrap().get_literal(), "^");
}
