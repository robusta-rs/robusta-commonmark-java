//! Same as `spec_core_test` but converts line endings to Windows-style CR+LF endings before parsing.

use robusta_commonmark_java::{Arena, parser::Parser};

use crate::common::{example_reader::read_examples, html_renderer::HtmlRenderer, read_fixture};

#[test]
fn test_html_rendering() {
    let parser = Parser::builder().build();
    // The spec says URL-escaping is optional, but the examples assume that it's enabled.
    let renderer = HtmlRenderer { percent_encode_urls: true, ..HtmlRenderer::default() };
    for example in read_examples(&read_fixture("spec.txt")) {
        let windows_style = example.source.replace('\n', "\r\n");
        let arena = Arena::new();
        let html = renderer.render(parser.parse(&arena, &windows_style));
        assert_eq!(html, example.html, "{windows_style:?}");
    }
}
