use robusta_commonmark_java::{Arena, ext::gfm::alerts::AlertsExtension, parser::Parser};

use crate::common::{
    alert_html_node_renderer, example_reader::read_examples, html_renderer::HtmlRenderer,
    read_fixture,
};

#[test]
fn test_html_rendering() {
    let parser = Parser::builder().extensions([&AlertsExtension::create() as _]).build();
    let renderer = HtmlRenderer {
        custom_node_renderer: Some(alert_html_node_renderer::render),
        ..HtmlRenderer::default()
    };
    for example in read_examples(&read_fixture("alerts-spec.txt")) {
        // The examples have a soft line break as GitHub renders it
        let expected = example.html.replace("<br>\n", "\n");
        let arena = Arena::new();
        let html = renderer.render(parser.parse(&arena, &example.source));
        assert_eq!(html, expected, "{:?}", example.source);
    }
}
