//! Pathological input cases (from commonmark.js).

use std::time::{Duration, Instant};

use crate::common;

const X: usize = 100_000;

#[track_caller]
fn assert_rendering(source: &str, expected: &str) {
    let start = Instant::now();
    common::assert_rendering(source, expected);
    let elapsed = start.elapsed();
    assert!(elapsed < Duration::from_secs(3), "took {elapsed:?}");
}

#[test]
fn nested_strong_emphasis() {
    // this is limited by the stack size because visitor is recursive
    let x = 500;
    assert_rendering(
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
fn nested_brackets() {
    let source = format!("{}a{}", "[".repeat(X), "]".repeat(X));
    assert_rendering(&source, &format!("<p>{source}</p>\n"));
}

#[test]
fn nested_block_quotes() {
    // this is limited by the stack size because visitor is recursive
    let x = 1000;
    assert_rendering(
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
