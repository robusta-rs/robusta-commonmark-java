use crate::common::{assert_rendering, render};

#[test]
fn empty() {
    assert_rendering("", "");
}

#[test]
fn null_character_should_be_replaced() {
    assert_rendering("foo\0bar", "<p>foo\u{FFFD}bar</p>\n");
}

#[test]
fn null_character_entity_should_be_replaced() {
    assert_rendering("foo&#0;bar", "<p>foo\u{FFFD}bar</p>\n");
}

#[test]
fn surrogate_character_reference_should_be_replaced() {
    // The reference is well-formed, but a surrogate is not a valid Unicode code point, so it must be replaced by U+FFFD
    // (same as cmark and commonmark.js)
    assert_rendering("&#xD800;", "<p>\u{FFFD}</p>\n");
    assert_rendering("&#55296;", "<p>\u{FFFD}</p>\n");
    assert_rendering("&#xDFFF;", "<p>\u{FFFD}</p>\n");
    assert_rendering("before&#xD800;after", "<p>before\u{FFFD}after</p>\n");
    // Code points outside the surrogate range are not affected
    assert_rendering("&#x1F600;", "<p>\u{1F600}</p>\n");
    assert_rendering("&#x10FFFF;", "<p>\u{10FFFF}</p>\n");
}

#[test]
fn cr_lf_as_line_separator_should_be_parsed() {
    assert_rendering("foo\r\nbar", "<p>foo\nbar</p>\n");
}

#[test]
fn cr_lf_at_end_should_be_parsed() {
    assert_rendering("foo\r\n", "<p>foo</p>\n");
}

#[test]
fn mixed_line_separators() {
    assert_rendering(
        "- a\n- b\r- c\r\n- d",
        "<ul>\n<li>a</li>\n<li>b</li>\n<li>c</li>\n<li>d</li>\n</ul>\n",
    );
    assert_rendering(
        "a\n\nb\r\rc\r\n\r\nd\n\re",
        "<p>a</p>\n<p>b</p>\n<p>c</p>\n<p>d</p>\n<p>e</p>\n",
    );
}

#[test]
fn surrogate_pair() {
    assert_rendering("surrogate pair: \u{1D11E}", "<p>surrogate pair: \u{1D11E}</p>\n");
}

#[test]
fn surrogate_pair_in_link_destination() {
    assert_rendering("[title](\u{1D11E})", "<p><a href=\"\u{1D11E}\">title</a></p>\n");
}

#[test]
fn html_block_declaration_with_lowercase_letter() {
    assert_rendering("<!doctype html>", "<!doctype html>\n");
    assert_rendering("<!x\nfoo>\nbar", "<!x\nfoo>\n<p>bar</p>\n");
}

#[test]
fn indented_code_block_with_mixed_tabs_and_spaces() {
    assert_rendering("    foo\n\tbar", "<pre><code>foo\nbar\n</code></pre>\n");
}

#[test]
fn tight_list_in_block_quote() {
    assert_rendering(
        "> *\n> * a",
        "<blockquote>\n<ul>\n<li></li>\n<li>a</li>\n</ul>\n</blockquote>\n",
    );
}

#[test]
fn loose_list_in_block_quote() {
    // Second line in block quote is considered blank for purpose of loose list
    assert_rendering(
        "> *\n>\n> * a",
        "<blockquote>\n<ul>\n<li></li>\n<li>\n<p>a</p>\n</li>\n</ul>\n</blockquote>\n",
    );
}

#[test]
fn line_with_only_spaces_after_list_bullet() {
    assert_rendering("-  \n  \n  foo\n", "<ul>\n<li></li>\n</ul>\n<p>foo</p>\n");
}

#[test]
fn list_with_two_spaces_for_first_bullet() {
    // We have two spaces after the bullet, but no content. With content, the next line would be required
    assert_rendering("*  \n  foo\n", "<ul>\n<li>foo</li>\n</ul>\n");
}

#[test]
fn ordered_list_marker_only() {
    assert_rendering("2.", "<ol start=\"2\">\n<li></li>\n</ol>\n");
}

#[test]
fn column_is_in_tab_on_previous_line() {
    assert_rendering(
        "- foo\n\n\tbar\n\n# baz\n",
        "<ul>\n<li>\n<p>foo</p>\n<p>bar</p>\n</li>\n</ul>\n<h1>baz</h1>\n",
    );
    assert_rendering(
        "- foo\n\n\tbar\n# baz\n",
        "<ul>\n<li>\n<p>foo</p>\n<p>bar</p>\n</li>\n</ul>\n<h1>baz</h1>\n",
    );
}

#[test]
fn link_label_with_bracket() {
    assert_rendering("[a[b]\n\n[a[b]: /", "<p>[a[b]</p>\n<p>[a[b]: /</p>\n");
    assert_rendering("[a]b]\n\n[a]b]: /", "<p>[a]b]</p>\n<p>[a]b]: /</p>\n");
    assert_rendering("[a[b]]\n\n[a[b]]: /", "<p>[a[b]]</p>\n<p>[a[b]]: /</p>\n");
}

#[test]
fn link_reference_definition_with_unbalanced_parens() {
    // Parentheses in a link destination must be balanced, otherwise it's not a definition
    assert_rendering("[foo]: (", "<p>[foo]: (</p>\n");
    assert_rendering("[foo]: (\nbar", "<p>[foo]: (\nbar</p>\n");
    assert_rendering("[foo]: a(b\n\n[foo]", "<p>[foo]: a(b</p>\n<p>[foo]</p>\n");
    assert_rendering(
        "[foo]: a(b \"t\"\n\n[foo]",
        "<p>[foo]: a(b &quot;t&quot;</p>\n<p>[foo]</p>\n",
    );
    assert_rendering("[foo]: a(b\t'q'\n\n[foo]", "<p>[foo]: a(b\t'q'</p>\n<p>[foo]</p>\n");
    assert_rendering("[foo]: a(b) \"t\"\n\n[foo]", "<p><a href=\"a(b)\" title=\"t\">foo</a></p>\n");
}

#[test]
fn list_can_not_interrupt_paragraph_with_only_link_reference_definitions() {
    // The paragraph is still open, so the same rules apply as for a paragraph with text: an ordered list must start with
    // 1 and an empty list item can not interrupt it
    assert_rendering(
        "[foo]: /url\n2. a\n\n[foo]",
        "<p>2. a</p>\n<p><a href=\"/url\">foo</a></p>\n",
    );
    assert_rendering("[foo]: /url\n-\n\n[foo]", "<p>-</p>\n<p><a href=\"/url\">foo</a></p>\n");
    assert_rendering("[foo]: /url \"t\"\n2. a", "<p>2. a</p>\n");
    assert_rendering("> [foo]: /url\n> 2. a", "<blockquote>\n<p>2. a</p>\n</blockquote>\n");
    // These can interrupt it
    assert_rendering("[foo]: /url\n1. a", "<ol>\n<li>a</li>\n</ol>\n");
    assert_rendering("[foo]: /url\n- a", "<ul>\n<li>a</li>\n</ul>\n");
}

#[test]
fn link_label_length() {
    let label1 = "a".repeat(999);
    assert_rendering(
        &format!("[foo][{label1}]\n\n[{label1}]: /"),
        "<p><a href=\"/\">foo</a></p>\n",
    );
    assert_rendering(
        &format!("[foo][x{label1}]\n\n[x{label1}]: /"),
        &format!("<p>[foo][x{label1}]</p>\n<p>[x{label1}]: /</p>\n"),
    );
    assert_rendering(
        &format!("[foo][\n{label1}]\n\n[\n{label1}]: /"),
        &format!("<p>[foo][\n{label1}]</p>\n<p>[\n{label1}]: /</p>\n"),
    );

    let label2 = "a\n".repeat(499);
    assert_rendering(
        &format!("[foo][{label2}]\n\n[{label2}]: /"),
        "<p><a href=\"/\">foo</a></p>\n",
    );
    assert_rendering(
        &format!("[foo][12{label2}]\n\n[12{label2}]: /"),
        &format!("<p>[foo][12{label2}]</p>\n<p>[12{label2}]: /</p>\n"),
    );
}

#[test]
fn link_destination_escaping() {
    // Backslash escapes `)`
    assert_rendering("[foo](\\))", "<p><a href=\")\">foo</a></p>\n");
    // ` ` is not escapable, so the backslash is a literal backslash and there's an optional space at the end
    assert_rendering("[foo](\\ )", "<p><a href=\"\\\">foo</a></p>\n");
    // Backslash is a literal, so valid
    assert_rendering("[foo](<a\\b>)", "<p><a href=\"a\\b\">foo</a></p>\n");
    // Backslash escapes `>` but there's another `>`, valid
    assert_rendering("[foo](<a\\>>)", "<p><a href=\"a&gt;\">foo</a></p>\n");

    // This is a tricky one. There's `<` so we try to parse it as a `<` link but fail.
    assert_rendering("[foo](<\\>)", "<p>[foo](&lt;&gt;)</p>\n");
}

// commonmark/CommonMark#468
#[test]
fn link_reference_backslash() {
    // Backslash escapes ']', so not a valid link label
    assert_rendering("[\\]: test", "<p>[]: test</p>\n");
    // Backslash is a literal, so valid
    assert_rendering("[a\\b]\n\n[a\\b]: test", "<p><a href=\"test\">a\\b</a></p>\n");
    // Backslash escapes `]` but there's another `]`, valid
    assert_rendering("[a\\]]\n\n[a\\]]: test", "<p><a href=\"test\">a]</a></p>\n");
}

// commonmark/cmark#177
#[test]
fn emphasis_multiple_of3_rule() {
    assert_rendering("a***b* c*", "<p>a*<em><em>b</em> c</em></p>\n");
}

// https://github.com/commonmark/cmark/issues/383
#[test]
fn emphasis() {
    assert_rendering(
        "*****Hello*world****",
        "<p>**<em><strong>Hello<em>world</em></strong></em></p>\n",
    );
}

#[test]
fn render_even_regexp_produces_stackoverflow() {
    render(
        "Contents: <!--[if gte mso 9]> <w:LatentStyles DefLockedState=\"false\" DefUnhideWhenUsed=\"false\" DefSemiHidden=\"false\" DefQFormat=\"false\" DefPriority=\"99\" LatentStyleCount=\"371\">  <w:xxx Locked=\"false\" Priority=\"52\" Name=\"Grid Table 7 Colorful 6\"/> <w:xxx Locked=\"false\" Priority=\"46\" Name=\"List Table 1 Light\"/> <w:xxx Locked=\"false\" Priority=\"47\" Name=\"List Table 2\"/> <w:xxx Locked=\"false\" Priority=\"48\" Name=\"List Table 3\"/> <w:xxx Locked=\"false\" Priority=\"49\" Name=\"List Table 4\"/> <w:xxx Locked=\"false\" Priority=\"50\" Name=\"List Table 5 Dark\"/> <w:xxx Locked=\"false\" Priority=\"51\" Name=\"List Table 6 Colorful\"/> <w:xxx Locked=\"false\" Priority=\"52\" Name=\"List Table 7 Colorful\"/> <w:xxx Locked=\"false\" Priority=\"46\" Name=\"List Table 1 Light Accent 1\"/> <w:xxx Locked=\"false\" Priority=\"47\" Name=\"List Table 2 Accent 1\"/> <w:xxx Locked=\"false\" Priority=\"48\" Name=\"List Table 3 Accent 1\"/> <w:xxx Locked=\"false\" Priority=\"49\" Name=\"List Table 4 Accent 1\"/> <w:xxx Locked=\"false\" Priority=\"50\" Name=\"List Table 5 Dark Accent 1\"/>  <w:xxx Locked=\"false\" Priority=\"52\" Name=\"List Table 7 Colorful Accent 1\"/> <w:xxx Locked=\"false\" Priority=\"46\" Name=\"List Table 1 Light Accent 2\"/> <w:xxx Locked=\"false\" Priority=\"47\" Name=\"List Table 2 Accent 2\"/> <w:xxx Locked=\"false\" Priority=\"48\" Name=\"List Table 3 Accent 2\"/> <w:xxx Locked=\"false\" Priority=\"49\" Name=\"List Table 4 Accent 2\"/> <w:xxx Locked=\"false\" Priority=\"50\" Name=\"List Table 5 Dark Accent 2\"/> <w:xxx Locked=\"false\" Priority=\"51\" Name=\"List Table 6 Colorful Accent 2\"/> <w:xxx Locked=\"false\" Priority=\"52\" Name=\"List Table 7 Colorful Accent 2\"/> <w:xxx Locked=\"false\" Priority=\"46\" Name=\"List Table 1 Light Accent 3\"/> <w:xxx Locked=\"false\" Priority=\"47\" Name=\"List Table 2 Accent 3\"/> <w:xxx Locked=\"false\" Priority=\"48\" Name=\"List Table 3 Accent 3\"/> <w:xxx Locked=\"false\" Priority=\"49\" Name=\"List Table 4 Accent 3\" /> <w:xxx Locked=\"false\" Priority=\"50\" Name=\"List Table 5 Dark Accent 3\"/><w:xxx Locked=\"false\" Priority=\"51\" Name=\"List Table 6 Colorful Accent 3\"/></xml>",
    );
}

#[test]
fn deeply_indented_list() {
    assert_rendering(
        "* one\n  * two\n    * three\n      * four",
        "<ul>\n<li>one\n<ul>\n<li>two\n<ul>\n<li>three\n<ul>\n<li>four</li>\n</ul>\n</li>\n</ul>\n</li>\n</ul>\n</li>\n</ul>\n",
    );
}

#[test]
fn trailing_tabs() {
    // The tab is not treated as 4 spaces here and so does not result in a hard line break, but is just preserved.
    // This matches what commonmark.js did at the time of writing.
    assert_rendering("a\t\nb\n", "<p>a\t\nb</p>\n");
}

#[test]
fn unicode_punctuation_emphasis() {
    // The character here is: U+12470 CUNEIFORM PUNCTUATION SIGN OLD ASSYRIAN WORD DIVIDER
    // Which is in Unicode category "Po" and needs 2 code units in UTF-16. That means to implement
    // it correctly, we need to check code points, not Java chars.
    // Note that currently the reference implementation doesn't implement this correctly (resulting in no <em>).
    assert_rendering("foo\u{12470}_(bar)_", "<p>foo\u{12470}<em>(bar)</em></p>\n");
}

#[test]
fn html_block_interrupting_list() {
    assert_rendering(
        "- <script>\n- some text\nsome other text\n</script>\n",
        "<ul>\n<li>\n<script>\n</li>\n<li>some text\nsome other text\n</script></li>\n</ul>\n",
    );

    assert_rendering(
        "- <script>\n- some text\nsome other text\n\n</script>\n",
        "<ul>\n<li>\n<script>\n</li>\n<li>some text\nsome other text</li>\n</ul>\n</script>\n",
    );
}

#[test]
fn emphasis_after_hard_line_break() {
    assert_rendering("Hello  \n**Bar**\nFoo\n", "<p>Hello<br />\n<strong>Bar</strong>\nFoo</p>\n");

    assert_rendering(
        "Hello  \n**Bar**  \nFoo\n",
        "<p>Hello<br />\n<strong>Bar</strong><br />\nFoo</p>\n",
    );
}

#[test]
fn code_spans_after_unclosed_backticks() {
    assert_rendering("`` `a` `c`", "<p>`` <code>a</code> <code>c</code></p>\n");
    assert_rendering("`` `a` `c` `e`", "<p>`` <code>a</code> <code>c</code> <code>e</code></p>\n");
}

#[test]
fn html_block_in_block_quote_after_partially_consumed_tab() {
    // The tab after ">" is 3 columns wide; one is consumed by the block quote marker and the remaining 2 belong to
    // the HTML block content, same as for other block types
    assert_rendering(">\t<div>", "<blockquote>\n  <div>\n</blockquote>\n");
    assert_rendering("> <div>\n>\tfoo", "<blockquote>\n<div>\n  foo\n</blockquote>\n");
}
