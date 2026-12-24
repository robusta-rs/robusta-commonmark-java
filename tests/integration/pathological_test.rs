//! Pathological input cases.

use std::time::{Duration, Instant};

use robusta_commonmark_java::{Arena, node::Node, parser::Parser};

use crate::common::{self, html_renderer::HtmlRenderer};

const X: usize = 100_000;

#[track_caller]
fn assert_timeout<F: FnOnce()>(test: F) {
    let start = Instant::now();
    test();
    let elapsed = start.elapsed();
    assert!(elapsed < Duration::from_secs(3), "took {elapsed:?}");
}

#[track_caller]
fn assert_rendering(source: &str, expected: &str) {
    assert_timeout(|| common::assert_rendering(source, expected));
}

#[track_caller]
fn assert_rendering_with(parser: &Parser, source: &str, expected: &str) {
    assert_timeout(|| {
        let arena = Arena::new();
        assert_eq!(HtmlRenderer::default().render(parser.parse(&arena, source)), expected);
    });
}

#[test]
fn nested_strong_emphasis() {
    // This is about parsing/rendering capacity, not about max_inline_nesting (which defaults to 100 and would otherwise
    // cap this at a much shallower depth even though every level here is a distinct, unambiguous emphasis/strong pair) --
    // so the limit is disabled and depth is instead limited by the stack size, because the visitor is recursive.
    let x = 500;
    assert_rendering_with(
        &Parser::builder().max_inline_nesting(usize::MAX).build(),
        &["*a **a ".repeat(x), "b".to_string(), " a** a*".repeat(x)].concat(),
        &format!("<p>{}b{}</p>\n", "<em>a <strong>a ".repeat(x), " a</strong> a</em>".repeat(x)),
    );
}

#[test]
fn emphasis_closers_with_no_openers() {
    assert_rendering(&"a_ ".repeat(X), &format!("<p>{}a_</p>\n", "a_ ".repeat(X - 1)));
}

#[test]
fn emphasis_openers_with_no_closers() {
    assert_rendering(&"_a ".repeat(X), &format!("<p>{}_a</p>\n", "_a ".repeat(X - 1)));
}

#[test]
fn link_closers_with_no_openers() {
    assert_rendering(&"a] ".repeat(X), &format!("<p>{}a]</p>\n", "a] ".repeat(X - 1)));
}

#[test]
fn link_openers_with_no_closers() {
    assert_rendering(&"[a ".repeat(X), &format!("<p>{}[a</p>\n", "[a ".repeat(X - 1)));
}

#[test]
fn link_openers_and_emphasis_closers() {
    assert_rendering(&"[ a_ ".repeat(X), &format!("<p>{}[ a_</p>\n", "[ a_ ".repeat(X - 1)));
}

#[test]
fn mismatched_openers_and_closers() {
    assert_rendering(&"*a_ ".repeat(X), &format!("<p>{}*a_</p>\n", "*a_ ".repeat(X - 1)));
}

#[test]
fn opener_search_lower_bound() {
    let source = format!("a**b{}", "c* ".repeat(80_000)); // ~240 KB
    assert_rendering(&source, &format!("<p>{}</p>\n", source.trim()));
}

#[test]
fn nested_brackets() {
    let source = format!("{}a{}", "[".repeat(X), "]".repeat(X));
    assert_rendering(&source, &format!("<p>{source}</p>\n"));
}

#[test]
fn nested_block_quotes() {
    // this is limited by the stack size because visitor is recursive
    let x = 1000;
    assert_rendering_with(
        &Parser::builder().max_open_block_parsers(usize::MAX).build(),
        &format!("{}a\n", "> ".repeat(x)),
        &format!("{}<p>a</p>\n{}", "<blockquote>\n".repeat(x), "</blockquote>\n".repeat(x)),
    );
}

#[test]
fn huge_horizontal_rule() {
    assert_rendering(&format!("{}\n", "*".repeat(10000)), "<hr />\n");
}

#[test]
fn backslash_in_link() {
    // See https://github.com/commonmark/commonmark.js/issues/157
    assert_rendering(
        &format!("[{}\n", "\\".repeat(X)),
        &format!("<p>[{}</p>\n", "\\".repeat(X / 2)),
    );
}

#[test]
fn unclosed_inline_links() {
    // See https://github.com/commonmark/commonmark.js/issues/129
    assert_rendering(&format!("{}\n", "[](".repeat(X)), &format!("<p>{}</p>\n", "[](".repeat(X)));
}

// The following cases each start an inline HTML construct whose terminator never occurs, so every occurrence used to scan
// the rest of the input again. They all contain a `>` close to each `<` so that the separate autolink scan for `>` stays
// cheap and only the inline HTML scanning is measured. The leading text keeps the line from starting with `<`, which
// would parse as an HTML block instead.

#[test]
fn html_processing_instructions_with_no_end() {
    // `?>` never occurs because of the space
    assert_rendering(&"x <? >".repeat(X), &format!("<p>{}</p>\n", "x &lt;? &gt;".repeat(X)));
}

#[test]
fn html_comments_with_no_end() {
    // `-->` never occurs because of the space
    assert_rendering(&"x <!-- >".repeat(X), &format!("<p>{}</p>\n", "x &lt;!-- &gt;".repeat(X)));
}

#[test]
fn html_cdata_with_no_end() {
    // `]]>` never occurs, there's no `]` at all
    assert_rendering(
        &"x <![CDATA[ >".repeat(X),
        &format!("<p>{}</p>\n", "x &lt;![CDATA[ &gt;".repeat(X)),
    );
}

#[test]
fn autolink_without_closer() {
    let count = 160_000;
    // 160 KB, no '>'
    assert_rendering(&"<".repeat(count), &format!("<p>{}</p>\n", "&lt;".repeat(count)));
}

#[test]
fn backticks_distinct_lengths() {
    // ~4.5 MB
    let source: String = (1..=3000).map(|i| "`".repeat(i) + "x").collect();
    assert_rendering(&source, &format!("<p>{source}</p>\n"));
}

#[test]
fn html_block_attributes() {
    // ~8 KB: "<a a a a ..." (no closing '>')
    let attributes = " a".repeat(4000);
    assert_rendering(&format!("<a{attributes}"), &format!("<p>&lt;a{attributes}</p>\n"));
}

#[test]
fn autolink_email() {
    // ~8 KB autolink
    let email = format!("a@{}a", "a.".repeat(4000));
    assert_rendering(
        &format!("<{email}>"),
        &format!("<p><a href=\"mailto:{email}\">{email}</a></p>\n"),
    );
}

// The following cases all nest inline nodes one level deeper for a small, constant amount of input, which would break the
// recursive renderer. They differ in how the nesting comes about, and are all limited by max_inline_nesting (which
// defaults to 100).

#[test]
fn nested_emphasis_same_pair() {
    // The same pair of runs is matched over and over, two characters at a time.
    let n = 40_000;
    assert_nesting_limited(&format!("{0}x{0}", "*".repeat(n)));
}

#[test]
fn nested_emphasis_reused_opener() {
    // One long run is matched against a series of single-character closers, each of which is used up immediately, so only
    // the opener is reused.
    let n = 40_000;
    assert_nesting_limited(&format!("{0}x{0}{1}", "*".repeat(n), "b*".repeat(n)));
}

#[test]
fn nested_emphasis_different_delimiters() {
    // Every level uses a different pair of runs, so no single delimiter is reused.
    let n = 40_000;
    assert_nesting_limited(&["*a ".repeat(n), " b*".repeat(n)].concat());
}

#[test]
fn nested_images() {
    // Images can contain images (unlike links, which can't contain links).
    let n = 40_000;
    assert_nesting_limited(&format!("{}x{}", "![".repeat(n), "](u)".repeat(n)));
}

#[test]
fn nested_images_parsing() {
    let n = 80_000;
    let md = format!("{}x{}", "![".repeat(n), "](u)".repeat(n)); // ~480 KB
    assert_timeout(|| {
        Parser::builder().build().parse(&Arena::new(), &md);
    });
}

#[test]
fn nested_emphasis_and_images_interleaved() {
    // Alternating between the two, to check that neither can be used to hide nesting from the limit of the other.
    let n = 20_000;
    assert_nesting_limited(&format!("{}x{}", "*![".repeat(n), "](u)*".repeat(n)));
    assert_nesting_limited(&format!("{}x{}", "![*".repeat(n), "*](u)".repeat(n)));
}

#[test]
fn paragraph_of_lines_that_try_block_starts() {
    // Lines that don't start with a letter make the parser try every block start (e.g. lists) while the paragraph
    // stays open; that must not cost O(lines) per line.
    let n = 1_000_000;
    assert_rendering(&"1\n".repeat(n), &format!("<p>{}1</p>\n", "1\n".repeat(n - 1)));
}

/// Assert that the source can be parsed and rendered without a stack overflow, and that the resulting tree is not nested
/// much deeper than the default `max_inline_nesting` of 100 (a few levels of slack for the block nodes and for a limit
/// being applied one level late).
#[track_caller]
fn assert_nesting_limited(source: &str) {
    assert_timeout(|| {
        let arena = Arena::new();
        let document = Parser::builder().build().parse(&arena, source);

        let nesting = nesting(document);
        assert!(nesting < 110, "{nesting}");

        // Doesn't overflow the stack (the renderer is recursive).
        HtmlRenderer::default().render(document);
    });
}

/// The depth of the deepest node, determined without recursion.
fn nesting<'a>(document: &'a Node<'a>) -> usize {
    let mut nodes = vec![(document, 0)];
    let mut max = 0;
    while let Some((node, depth)) = nodes.pop() {
        max = max.max(depth);
        let mut child = node.get_first_child();
        while let Some(current) = child {
            nodes.push((current, depth + 1));
            child = current.get_next();
        }
    }
    max
}
