use robusta_commonmark_java::{
    Arena,
    node::{AbstractVisitor, Node},
    parser::Parser,
};

use crate::common::{
    example_reader::read_examples, html_renderer::HtmlRenderer, nodes::get_children, read_fixture,
};

struct ContiguousTextVisitor<'s> {
    source: &'s str,
}

impl<'a> AbstractVisitor<'a> for ContiguousTextVisitor<'_> {
    fn visit_children(&mut self, parent: &'a Node<'a>) {
        let children = get_children(parent);
        assert!(
            parent.as_text().is_none() || children.is_empty(),
            "Text node is not allowed to have children, source: {:?}",
            self.source
        );
        assert!(
            !children
                .windows(2)
                .any(|pair| pair[0].as_text().is_some() && pair[1].as_text().is_some()),
            "Adjacent text nodes found, source: {:?}",
            self.source
        );
        for child in children {
            child.accept(self);
        }
    }
}

#[test]
fn test_text_nodes_contiguous() {
    let parser = Parser::builder().build();
    for example in read_examples(&read_fixture("spec.txt")) {
        let arena = Arena::new();
        parser
            .parse(&arena, &example.source)
            .accept(&mut ContiguousTextVisitor { source: &example.source });
    }
}

#[test]
fn test_html_rendering() {
    let parser = Parser::builder().build();
    // The spec says URL-escaping is optional, but the examples assume that it's enabled.
    let renderer = HtmlRenderer { percent_encode_urls: true, ..HtmlRenderer::default() };
    for example in read_examples(&read_fixture("spec.txt")) {
        let arena = Arena::new();
        let html = renderer.render(parser.parse(&arena, &example.source));
        assert_eq!(html, example.html, "{:?}", example.source);
    }
}
