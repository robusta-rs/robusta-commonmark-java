//! Tests that the spec examples still render the same with all extensions enabled.

use robusta_commonmark_java::{Arena, parser::Parser};

use crate::common::{example_reader::read_examples, extensions, read_fixture};

const OVERRIDDEN_EXAMPLES: [(&str, &str); 8] = [
    // Not a spec autolink because of space, but the resulting text contains a valid URL
    (
        "<https://foo.bar/baz bim>\n",
        "<p>&lt;<a href=\"https://foo.bar/baz\">https://foo.bar/baz</a> bim&gt;</p>\n",
    ),
    // Not a spec autolink, but the resulting text contains a valid email
    (
        "<foo\\+@bar.example.com>\n",
        "<p>&lt;<a href=\"mailto:foo+@bar.example.com\">foo+@bar.example.com</a>&gt;</p>\n",
    ),
    // Not a spec autolink because of unknown scheme, but autolink extension doesn't limit schemes
    (
        "<heck://bing.bong>\n",
        "<p>&lt;<a href=\"heck://bing.bong%3E\">heck://bing.bong&gt;</a></p>\n",
    ),
    // Not a spec autolink because of spaces, but autolink extension doesn't limit schemes
    ("< https://foo.bar >\n", "<p>&lt; <a href=\"https://foo.bar\">https://foo.bar</a> &gt;</p>\n"),
    // Plain autolink
    ("https://example.com\n", "<p><a href=\"https://example.com\">https://example.com</a></p>\n"),
    // Plain autolink
    (
        "foo@bar.example.com\n",
        "<p><a href=\"mailto:foo@bar.example.com\">foo@bar.example.com</a></p>\n",
    ),
    // YAML front matter block
    ("---\nFoo\n---\nBar\n---\nBaz\n", "<h2>Bar</h2>\n<p>Baz</p>\n"),
    ("---\n---\n", ""),
];

#[test]
fn html_rendering() {
    assert_html_rendering(&extensions::parser_builder().build());
}

#[track_caller]
pub fn assert_html_rendering(parser: &Parser) {
    let renderer = extensions::renderer();
    for example in read_examples(&read_fixture("spec.txt")) {
        let arena = Arena::new();
        let html = renderer.render(parser.parse(&arena, &example.source));
        let expected_html = OVERRIDDEN_EXAMPLES
            .iter()
            .find(|(source, _)| *source == example.source)
            .map_or(example.html.as_str(), |(_, html)| html);
        assert_eq!(html, expected_html, "{:?}", example.source);
    }
}
