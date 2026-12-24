use robusta_commonmark_java::{
    Arena,
    ext::autolink::{AutolinkExtension, AutolinkType},
    node::SourceSpan,
    parser::{IncludeSourceSpans, Parser},
};

use crate::common::html_renderer::HtmlRenderer;

#[test]
fn one_text_node() {
    assert_rendering(
        "foo http://one.org/ bar http://two.org/",
        "<p>foo <a href=\"http://one.org/\">http://one.org/</a> bar <a href=\"http://two.org/\">http://two.org/</a></p>\n",
    );
}

#[test]
fn text_node_and_others() {
    assert_rendering(
        "foo http://one.org/ bar `code` baz http://two.org/",
        "<p>foo <a href=\"http://one.org/\">http://one.org/</a> bar <code>code</code> baz <a href=\"http://two.org/\">http://two.org/</a></p>\n",
    );
}

#[test]
fn tricky() {
    assert_rendering(
        "http://example.com/one. Example 2 (see http://example.com/two). Example 3: http://example.com/foo_(bar)",
        "<p><a href=\"http://example.com/one\">http://example.com/one</a>. \
         Example 2 (see <a href=\"http://example.com/two\">http://example.com/two</a>). \
         Example 3: <a href=\"http://example.com/foo_(bar)\">http://example.com/foo_(bar)</a></p>\n",
    );
}

#[test]
fn email_uses_mailto() {
    assert_rendering(
        "foo@example.com",
        "<p><a href=\"mailto:foo@example.com\">foo@example.com</a></p>\n",
    );
}

#[test]
fn email_with_tld_not_linked() {
    assert_rendering("foo@com", "<p>foo@com</p>\n");
}

#[test]
fn dont_link_text_within_links() {
    assert_rendering(
        "<http://example.com>",
        "<p><a href=\"http://example.com\">http://example.com</a></p>\n",
    );
}

#[test]
fn www_links() {
    assert_rendering(
        "www.example.com",
        "<p><a href=\"http://www.example.com\">www.example.com</a></p>\n",
    );
}

#[test]
fn no_www_links() {
    let arena = Arena::new();
    let extension =
        AutolinkExtension::builder().link_types([AutolinkType::Url, AutolinkType::Email]).build();
    let parser = Parser::builder().extensions([&extension as _]).build();
    let html = HtmlRenderer::default().render(parser.parse(&arena, "www.example.com"));
    assert_eq!(html, "<p>www.example.com</p>\n");
}

#[test]
fn source_spans() {
    let arena = Arena::new();
    let parser = Parser::builder()
        .extensions([&AutolinkExtension::create() as _])
        .include_source_spans(IncludeSourceSpans::BlocksAndInlines)
        .build();
    let document = parser.parse(
        &arena,
        "abc\n\
         http://example.com/one\n\
         def http://example.com/two\n\
         ghi http://example.com/three jkl",
    );

    let paragraph = document.get_first_child().unwrap();
    let abc = paragraph.get_first_child().unwrap();
    assert!(abc.as_text().is_some());
    assert_eq!(*abc.get_source_spans(), [SourceSpan::of(0, 0, 0, 3)]);

    let soft_line_break = abc.get_next().unwrap();
    assert!(soft_line_break.as_soft_line_break().is_some());

    let one = soft_line_break.get_next().unwrap();
    assert_eq!(one.as_link().unwrap().get_destination(), "http://example.com/one");
    assert_eq!(*one.get_source_spans(), [SourceSpan::of(1, 0, 4, 22)]);

    let soft_line_break = one.get_next().unwrap();
    assert!(soft_line_break.as_soft_line_break().is_some());

    let def = soft_line_break.get_next().unwrap();
    assert_eq!(def.as_text().unwrap().get_literal(), "def ");
    assert_eq!(*def.get_source_spans(), [SourceSpan::of(2, 0, 27, 4)]);

    let two = def.get_next().unwrap();
    assert_eq!(two.as_link().unwrap().get_destination(), "http://example.com/two");
    assert_eq!(*two.get_source_spans(), [SourceSpan::of(2, 4, 31, 22)]);

    let soft_line_break = two.get_next().unwrap();
    assert!(soft_line_break.as_soft_line_break().is_some());

    let ghi = soft_line_break.get_next().unwrap();
    assert_eq!(ghi.as_text().unwrap().get_literal(), "ghi ");
    assert_eq!(*ghi.get_source_spans(), [SourceSpan::of(3, 0, 54, 4)]);

    let three = ghi.get_next().unwrap();
    assert_eq!(three.as_link().unwrap().get_destination(), "http://example.com/three");
    assert_eq!(*three.get_source_spans(), [SourceSpan::of(3, 4, 58, 24)]);

    let jkl = three.get_next().unwrap();
    assert_eq!(jkl.as_text().unwrap().get_literal(), " jkl");
    assert_eq!(*jkl.get_source_spans(), [SourceSpan::of(3, 28, 82, 4)]);
}

/// A literal can be longer than its source, here with an entity and with a `\0`.
#[test]
fn source_spans_of_longer_literal() {
    let parser = Parser::builder()
        .extensions([&AutolinkExtension::create() as _])
        .include_source_spans(IncludeSourceSpans::BlocksAndInlines)
        .build();
    let arena = Arena::new();
    for (source, expected) in [
        ("&nGt; http://a.b", SourceSpan::of(0, 7, 7, 9)),
        ("\0 http://a.b", SourceSpan::of(0, 4, 4, 8)),
    ] {
        let paragraph = parser.parse(&arena, source).get_first_child().unwrap();
        let link = paragraph.get_last_child().unwrap();
        assert_eq!(link.as_link().unwrap().get_destination(), "http://a.b");
        assert_eq!(*link.get_source_spans(), [expected], "{source:?}");
    }
}

#[track_caller]
fn assert_rendering(source: &str, expected: &str) {
    let arena = Arena::new();
    let parser = Parser::builder().extensions([&AutolinkExtension::create() as _]).build();
    let html = HtmlRenderer::default().render(parser.parse(&arena, source));
    assert_eq!(html, expected, "{source:?}");
}
