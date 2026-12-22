use robusta_commonmark_java::{Arena, parser::Parser};

use crate::common::{example_reader::read_examples, html_renderer::HtmlRenderer, read_fixture};

const OVERRIDDEN_EXAMPLES: [(&str, &str); 2] = [
    // The only difference is that we don't change `%28` and `%29` to `(` and `)` (percent encoding is preserved)
    (
        "[XSS](javascript&amp;colon;alert%28&#039;XSS&#039;%29)\n",
        "<p><a href=\"javascript&amp;colon;alert%28'XSS'%29\">XSS</a></p>\n",
    ),
    // Callers should handle BOMs
    ("\u{FEFF}# Hi\n", "<p>\u{FEFF}# Hi</p>\n"),
];

#[test]
fn test_html_rendering() {
    let parser = Parser::builder().build();
    // The spec says URL-escaping is optional, but the examples assume that it's enabled.
    let renderer = HtmlRenderer { percent_encode_urls: true, ..HtmlRenderer::default() };
    for name in ["cmark-regression.txt", "commonmark.js-regression.txt"] {
        for example in read_examples(&read_fixture(name)) {
            let overridden =
                OVERRIDDEN_EXAMPLES.iter().find(|(source, _)| *source == example.source);
            let expected_html = overridden.map_or(example.html.as_str(), |(_, html)| *html);
            let arena = Arena::new();
            let html = renderer.render(parser.parse(&arena, &example.source));
            assert_eq!(html, expected_html, "{:?}", example.source);
        }
    }
}
