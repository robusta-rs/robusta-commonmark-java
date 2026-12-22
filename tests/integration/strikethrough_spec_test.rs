use robusta_commonmark_java::{
    Arena, ext::gfm::strikethrough::StrikethroughExtension, parser::Parser,
};

use crate::common::{
    example_reader::read_examples, html_renderer::HtmlRenderer, read_fixture,
    strikethrough_html_node_renderer,
};

#[test]
fn test_html_rendering() {
    let parser = Parser::builder().extensions([&StrikethroughExtension::create() as _]).build();
    let renderer = HtmlRenderer {
        custom_node_renderer: Some(strikethrough_html_node_renderer::render),
        ..HtmlRenderer::default()
    };
    for example in read_examples(&read_fixture("gfm-spec.txt")) {
        if example.info.contains("strikethrough") {
            let arena = Arena::new();
            let html = renderer.render(parser.parse(&arena, &example.source));
            assert_eq!(html, example.html, "{:?}", example.source);
        }
    }
}
