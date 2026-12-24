use crate::common::assert_rendering;

#[test]
fn tight() {
    assert_rendering(
        "- foo\n- bar\n+ baz\n",
        "<ul>\n<li>foo</li>\n<li>bar</li>\n</ul>\n<ul>\n<li>baz</li>\n</ul>\n",
    );
}

#[test]
fn loose() {
    assert_rendering(
        "- foo\n\n- bar\n\n\n- baz\n",
        "<ul>\n<li>\n<p>foo</p>\n</li>\n<li>\n<p>bar</p>\n</li>\n<li>\n<p>baz</p>\n</li>\n</ul>\n",
    );
}

#[test]
fn loose_nested() {
    assert_rendering(
        "- foo\n  - bar\n\n\n    baz",
        "<ul>\n<li>foo\n<ul>\n<li>\n<p>bar</p>\n<p>baz</p>\n</li>\n</ul>\n</li>\n</ul>\n",
    );
}

#[test]
fn loose_nested2() {
    assert_rendering(
        "- a\n  - b\n\n    c\n- d\n",
        "<ul>\n<li>a\n<ul>\n<li>\n<p>b</p>\n<p>c</p>\n</li>\n</ul>\n</li>\n<li>d</li>\n</ul>\n",
    );
}

#[test]
fn loose_outer() {
    assert_rendering(
        "- foo\n  - bar\n\n\n  baz",
        "<ul>\n<li>\n<p>foo</p>\n<ul>\n<li>bar</li>\n</ul>\n<p>baz</p>\n</li>\n</ul>\n",
    );
}

#[test]
fn loose_list_item() {
    assert_rendering("- one\n\n  two\n", "<ul>\n<li>\n<p>one</p>\n<p>two</p>\n</li>\n</ul>\n");
}

#[test]
fn tight_with_blank_line_after() {
    assert_rendering("- foo\n- bar\n\n", "<ul>\n<li>foo</li>\n<li>bar</li>\n</ul>\n");
}

#[test]
fn tight_list_with_code_block() {
    assert_rendering(
        "- a\n- ```\n  b\n\n\n  ```\n- c\n",
        "<ul>\n<li>a</li>\n<li>\n<pre><code>b\n\n\n</code></pre>\n</li>\n<li>c</li>\n</ul>\n",
    );
}

#[test]
fn tight_list_with_code_block2() {
    assert_rendering(
        "* foo\n  ```\n  bar\n\n  ```\n  baz\n",
        "<ul>\n<li>foo\n<pre><code>bar\n\n</code></pre>\nbaz</li>\n</ul>\n",
    );
}

#[test]
fn loose_empty_list_item() {
    assert_rendering(
        "* a\n*\n\n* c",
        "<ul>\n<li>\n<p>a</p>\n</li>\n<li></li>\n<li>\n<p>c</p>\n</li>\n</ul>\n",
    );
}

#[test]
fn loose_blank_line_after_code_block() {
    assert_rendering(
        "1. ```\n   foo\n   ```\n\n   bar",
        "<ol>\n<li>\n<pre><code>foo\n</code></pre>\n<p>bar</p>\n</li>\n</ol>\n",
    );
}

#[test]
fn loose_blank_line_after_html_block() {
    assert_rendering(
        "- <!-- comment -->\n\n  bar\n",
        "<ul>\n<li>\n<!-- comment -->\n<p>bar</p>\n</li>\n</ul>\n",
    );
}

#[test]
fn loose_blank_line_after_indented_code_block() {
    assert_rendering(
        "-     foo\n\n  bar\n",
        "<ul>\n<li>\n<pre><code>foo\n</code></pre>\n<p>bar</p>\n</li>\n</ul>\n",
    );
}

#[test]
fn loose_blank_line_after_setext_heading() {
    assert_rendering(
        "- foo\n  -\n\n  bar\n",
        "<ul>\n<li>\n<h2>foo</h2>\n<p>bar</p>\n</li>\n</ul>\n",
    );
}

#[test]
fn tight_list_with_indented_code_block() {
    assert_rendering(
        "-     foo\n\n      bar\n  baz\n",
        "<ul>\n<li>\n<pre><code>foo\n\nbar\n</code></pre>\nbaz</li>\n</ul>\n",
    );
}

#[test]
fn tight_outer_with_loose_nested() {
    // The blank line is between two blocks of the nested item, not between two blocks of the outer item.
    assert_rendering(
        "- a\n  - b\n\n    c\n  # d\n",
        "<ul>\n<li>a\n<ul>\n<li>\n<p>b</p>\n<p>c</p>\n</li>\n</ul>\n<h1>d</h1>\n</li>\n</ul>\n",
    );
}
