use std::sync::{Arc, Mutex};

use robusta_commonmark_java::{
    Arena,
    parser::{
        InlineParserContext, Parser,
        beta::{LinkInfo, LinkProcessor, LinkResult, Scanner},
    },
};

use crate::common::nodes::find;

#[test]
fn link_text_is_available_during_processing() {
    let arena = Arena::new();
    let texts = Arc::default();
    let parser = Parser::builder().link_processor(TextLinkProcessor(Arc::clone(&texts))).build();
    parser.parse(&arena, "![outer\n![inner](image)](outer)\n\n[other](url)");
    parser.parse(&arena, "[another](url)");

    assert_eq!(*texts.lock().unwrap(), ["inner", "outer\n![inner](image)", "other", "another"]);
}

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

struct TextLinkProcessor(Arc<Mutex<Vec<String>>>);

impl LinkProcessor for TextLinkProcessor {
    fn process<'a>(
        &self,
        info: &dyn LinkInfo<'a>,
        scanner: &mut Scanner<'a>,
        _context: &dyn InlineParserContext<'a>,
    ) -> Option<LinkResult<'a>> {
        let position = scanner.position();
        self.0.lock().unwrap().push(info.text(scanner).to_string());
        assert_eq!(scanner.position(), position);
        LinkResult::none()
    }
}
