use std::collections::VecDeque;

use robusta_commonmark_java::{
    Arena,
    node::{Node, SourceSpan},
    parser::{IncludeSourceSpans, Parser},
};

use crate::common::source_span_renderer;

fn parser() -> Parser {
    Parser::builder().include_source_spans(IncludeSourceSpans::Blocks).build()
}

fn inlines_parser() -> Parser {
    Parser::builder().include_source_spans(IncludeSourceSpans::BlocksAndInlines).build()
}

#[test]
fn paragraph() {
    assert_spans("foo\n", |node| node.as_paragraph().is_some(), &[SourceSpan::of(0, 0, 0, 3)]);
    assert_spans(
        "foo\nbar\n",
        |node| node.as_paragraph().is_some(),
        &[SourceSpan::of(0, 0, 0, 3), SourceSpan::of(1, 0, 4, 3)],
    );
    assert_spans(
        "  foo\n  bar\n",
        |node| node.as_paragraph().is_some(),
        &[SourceSpan::of(0, 0, 0, 5), SourceSpan::of(1, 0, 6, 5)],
    );
    assert_spans(
        "> foo\n> bar\n",
        |node| node.as_paragraph().is_some(),
        &[SourceSpan::of(0, 2, 2, 3), SourceSpan::of(1, 2, 8, 3)],
    );
    assert_spans(
        "* foo\n  bar\n",
        |node| node.as_paragraph().is_some(),
        &[SourceSpan::of(0, 2, 2, 3), SourceSpan::of(1, 2, 8, 3)],
    );
    assert_spans(
        "* foo\nbar\n",
        |node| node.as_paragraph().is_some(),
        &[SourceSpan::of(0, 2, 2, 3), SourceSpan::of(1, 0, 6, 3)],
    );
}

#[test]
fn thematic_break() {
    assert_spans("---\n", |node| node.as_thematic_break().is_some(), &[SourceSpan::of(0, 0, 0, 3)]);
    assert_spans(
        "  ---\n",
        |node| node.as_thematic_break().is_some(),
        &[SourceSpan::of(0, 0, 0, 5)],
    );
    assert_spans(
        "> ---\n",
        |node| node.as_thematic_break().is_some(),
        &[SourceSpan::of(0, 2, 2, 3)],
    );
}

#[test]
fn atx_heading() {
    assert_spans("# foo", |node| node.as_heading().is_some(), &[SourceSpan::of(0, 0, 0, 5)]);
    assert_spans(" # foo", |node| node.as_heading().is_some(), &[SourceSpan::of(0, 0, 0, 6)]);
    assert_spans("## foo ##", |node| node.as_heading().is_some(), &[SourceSpan::of(0, 0, 0, 9)]);
    assert_spans("> # foo", |node| node.as_heading().is_some(), &[SourceSpan::of(0, 2, 2, 5)]);
}

#[test]
fn setext_heading() {
    assert_spans(
        "foo\n===\n",
        |node| node.as_heading().is_some(),
        &[SourceSpan::of(0, 0, 0, 3), SourceSpan::of(1, 0, 4, 3)],
    );
    assert_spans(
        "foo\nbar\n====\n",
        |node| node.as_heading().is_some(),
        &[SourceSpan::of(0, 0, 0, 3), SourceSpan::of(1, 0, 4, 3), SourceSpan::of(2, 0, 8, 4)],
    );
    assert_spans(
        "  foo\n  ===\n",
        |node| node.as_heading().is_some(),
        &[SourceSpan::of(0, 0, 0, 5), SourceSpan::of(1, 0, 6, 5)],
    );
    assert_spans(
        "> foo\n> ===\n",
        |node| node.as_heading().is_some(),
        &[SourceSpan::of(0, 2, 2, 3), SourceSpan::of(1, 2, 8, 3)],
    );
}

#[test]
fn indented_code_block() {
    assert_spans(
        "    foo\n",
        |node| node.as_indented_code_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 7)],
    );
    assert_spans(
        "     foo\n",
        |node| node.as_indented_code_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 8)],
    );
    assert_spans(
        "\tfoo\n",
        |node| node.as_indented_code_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 4)],
    );
    assert_spans(
        " \tfoo\n",
        |node| node.as_indented_code_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 5)],
    );
    assert_spans(
        "  \tfoo\n",
        |node| node.as_indented_code_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 6)],
    );
    assert_spans(
        "   \tfoo\n",
        |node| node.as_indented_code_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 7)],
    );
    assert_spans(
        "    \tfoo\n",
        |node| node.as_indented_code_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 8)],
    );
    assert_spans(
        "    \t foo\n",
        |node| node.as_indented_code_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 9)],
    );
    assert_spans(
        "\t foo\n",
        |node| node.as_indented_code_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 5)],
    );
    assert_spans(
        "\t  foo\n",
        |node| node.as_indented_code_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 6)],
    );
    assert_spans(
        "    foo\n     bar\n",
        |node| node.as_indented_code_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 7), SourceSpan::of(1, 0, 8, 8)],
    );
    assert_spans(
        "    foo\n\tbar\n",
        |node| node.as_indented_code_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 7), SourceSpan::of(1, 0, 8, 4)],
    );
    assert_spans(
        "    foo\n    \n     \n",
        |node| node.as_indented_code_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 7), SourceSpan::of(1, 0, 8, 4), SourceSpan::of(2, 0, 13, 5)],
    );
    assert_spans(
        ">     foo\n",
        |node| node.as_indented_code_block().is_some(),
        &[SourceSpan::of(0, 2, 2, 7)],
    );
}

#[test]
fn fenced_code_block() {
    assert_spans(
        "```\nfoo\n```\n",
        |node| node.as_fenced_code_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 3), SourceSpan::of(1, 0, 4, 3), SourceSpan::of(2, 0, 8, 3)],
    );
    assert_spans(
        "```\n foo\n```\n",
        |node| node.as_fenced_code_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 3), SourceSpan::of(1, 0, 4, 4), SourceSpan::of(2, 0, 9, 3)],
    );
    assert_spans(
        "```\nfoo\nbar\n```\n",
        |node| node.as_fenced_code_block().is_some(),
        &[
            SourceSpan::of(0, 0, 0, 3),
            SourceSpan::of(1, 0, 4, 3),
            SourceSpan::of(2, 0, 8, 3),
            SourceSpan::of(3, 0, 12, 3),
        ],
    );
    assert_spans(
        "```\nfoo\nbar\n```\n",
        |node| node.as_fenced_code_block().is_some(),
        &[
            SourceSpan::of(0, 0, 0, 3),
            SourceSpan::of(1, 0, 4, 3),
            SourceSpan::of(2, 0, 8, 3),
            SourceSpan::of(3, 0, 12, 3),
        ],
    );
    assert_spans(
        "   ```\n   foo\n   ```\n",
        |node| node.as_fenced_code_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 6), SourceSpan::of(1, 0, 7, 6), SourceSpan::of(2, 0, 14, 6)],
    );
    assert_spans(
        " ```\n foo\nfoo\n```\n",
        |node| node.as_fenced_code_block().is_some(),
        &[
            SourceSpan::of(0, 0, 0, 4),
            SourceSpan::of(1, 0, 5, 4),
            SourceSpan::of(2, 0, 10, 3),
            SourceSpan::of(3, 0, 14, 3),
        ],
    );
    assert_spans(
        "```info\nfoo\n```\n",
        |node| node.as_fenced_code_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 7), SourceSpan::of(1, 0, 8, 3), SourceSpan::of(2, 0, 12, 3)],
    );
    assert_spans(
        "* ```\n  foo\n  ```\n",
        |node| node.as_fenced_code_block().is_some(),
        &[SourceSpan::of(0, 2, 2, 3), SourceSpan::of(1, 2, 8, 3), SourceSpan::of(2, 2, 14, 3)],
    );
    assert_spans(
        "> ```\n> foo\n> ```\n",
        |node| node.as_fenced_code_block().is_some(),
        &[SourceSpan::of(0, 2, 2, 3), SourceSpan::of(1, 2, 8, 3), SourceSpan::of(2, 2, 14, 3)],
    );

    let arena = Arena::new();
    let document = parser().parse(&arena, "```\nfoo\n```\nbar\n");
    let paragraph = document.get_last_child().unwrap();
    assert_eq!(*paragraph.get_source_spans(), [SourceSpan::of(3, 0, 12, 3)]);
}

#[test]
fn html_block() {
    assert_spans("<div>\n", |node| node.as_html_block().is_some(), &[SourceSpan::of(0, 0, 0, 5)]);
    assert_spans(
        " <div>\n foo\n </div>\n",
        |node| node.as_html_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 6), SourceSpan::of(1, 0, 7, 4), SourceSpan::of(2, 0, 12, 7)],
    );
    assert_spans("* <div>\n", |node| node.as_html_block().is_some(), &[SourceSpan::of(0, 2, 2, 5)]);
}

#[test]
fn block_quote() {
    assert_spans(">foo\n", |node| node.as_block_quote().is_some(), &[SourceSpan::of(0, 0, 0, 4)]);
    assert_spans("> foo\n", |node| node.as_block_quote().is_some(), &[SourceSpan::of(0, 0, 0, 5)]);
    assert_spans(">  foo\n", |node| node.as_block_quote().is_some(), &[SourceSpan::of(0, 0, 0, 6)]);
    assert_spans(" > foo\n", |node| node.as_block_quote().is_some(), &[SourceSpan::of(0, 0, 0, 6)]);
    assert_spans(
        "   > foo\n  > bar\n",
        |node| node.as_block_quote().is_some(),
        &[SourceSpan::of(0, 0, 0, 8), SourceSpan::of(1, 0, 9, 7)],
    );
    // Lazy continuations
    assert_spans(
        "> foo\nbar\n",
        |node| node.as_block_quote().is_some(),
        &[SourceSpan::of(0, 0, 0, 5), SourceSpan::of(1, 0, 6, 3)],
    );
    assert_spans(
        "> foo\nbar\n> baz\n",
        |node| node.as_block_quote().is_some(),
        &[SourceSpan::of(0, 0, 0, 5), SourceSpan::of(1, 0, 6, 3), SourceSpan::of(2, 0, 10, 5)],
    );
    assert_spans(
        "> > foo\nbar\n",
        |node| node.as_block_quote().is_some(),
        &[SourceSpan::of(0, 0, 0, 7), SourceSpan::of(1, 0, 8, 3)],
    );
}

#[test]
fn list_block() {
    assert_spans("* foo\n", |node| node.as_list_block().is_some(), &[SourceSpan::of(0, 0, 0, 5)]);
    assert_spans(
        "* foo\n  bar\n",
        |node| node.as_list_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 5), SourceSpan::of(1, 0, 6, 5)],
    );
    assert_spans(
        "* foo\n* bar\n",
        |node| node.as_list_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 5), SourceSpan::of(1, 0, 6, 5)],
    );
    assert_spans(
        "* foo\n  # bar\n",
        |node| node.as_list_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 5), SourceSpan::of(1, 0, 6, 7)],
    );
    assert_spans(
        "* foo\n  * bar\n",
        |node| node.as_list_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 5), SourceSpan::of(1, 0, 6, 7)],
    );
    assert_spans(
        "* foo\n> bar\n",
        |node| node.as_list_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 5)],
    );
    assert_spans("> * foo\n", |node| node.as_list_block().is_some(), &[SourceSpan::of(0, 2, 2, 5)]);

    // Lazy continuations
    assert_spans(
        "* foo\nbar\nbaz",
        |node| node.as_list_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 5), SourceSpan::of(1, 0, 6, 3), SourceSpan::of(2, 0, 10, 3)],
    );
    assert_spans(
        "* foo\nbar\n* baz",
        |node| node.as_list_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 5), SourceSpan::of(1, 0, 6, 3), SourceSpan::of(2, 0, 10, 5)],
    );
    assert_spans(
        "* foo\n  * bar\nbaz",
        |node| node.as_list_block().is_some(),
        &[SourceSpan::of(0, 0, 0, 5), SourceSpan::of(1, 0, 6, 7), SourceSpan::of(2, 0, 14, 3)],
    );

    let arena = Arena::new();
    let document = parser().parse(&arena, "* foo\n  * bar\n");
    let list_block =
        document.get_first_child().unwrap().get_first_child().unwrap().get_last_child().unwrap();
    assert_eq!(*list_block.get_source_spans(), [SourceSpan::of(1, 2, 8, 5)]);
}

#[test]
fn list_item() {
    assert_spans("* foo\n", |node| node.as_list_item().is_some(), &[SourceSpan::of(0, 0, 0, 5)]);
    assert_spans(" * foo\n", |node| node.as_list_item().is_some(), &[SourceSpan::of(0, 0, 0, 6)]);
    assert_spans("  * foo\n", |node| node.as_list_item().is_some(), &[SourceSpan::of(0, 0, 0, 7)]);
    assert_spans("   * foo\n", |node| node.as_list_item().is_some(), &[SourceSpan::of(0, 0, 0, 8)]);
    assert_spans(
        "*\n  foo\n",
        |node| node.as_list_item().is_some(),
        &[SourceSpan::of(0, 0, 0, 1), SourceSpan::of(1, 0, 2, 5)],
    );
    assert_spans(
        "*\n  foo\n  bar\n",
        |node| node.as_list_item().is_some(),
        &[SourceSpan::of(0, 0, 0, 1), SourceSpan::of(1, 0, 2, 5), SourceSpan::of(2, 0, 8, 5)],
    );
    assert_spans("> * foo\n", |node| node.as_list_item().is_some(), &[SourceSpan::of(0, 2, 2, 5)]);

    // Lazy continuations
    assert_spans(
        "* foo\nbar\n",
        |node| node.as_list_item().is_some(),
        &[SourceSpan::of(0, 0, 0, 5), SourceSpan::of(1, 0, 6, 3)],
    );
    assert_spans(
        "* foo\nbar\nbaz\n",
        |node| node.as_list_item().is_some(),
        &[SourceSpan::of(0, 0, 0, 5), SourceSpan::of(1, 0, 6, 3), SourceSpan::of(2, 0, 10, 3)],
    );
}

#[test]
fn link_reference_definition() {
    // This is tricky due to how link reference definition parsing works. It is stripped from the paragraph if it's
    // successfully parsed, otherwise it stays part of the paragraph.
    let arena = Arena::new();
    let document = parser().parse(&arena, "[foo]: /url\ntext\n");

    let link_reference_definition = document.get_first_child().unwrap();
    assert_eq!(*link_reference_definition.get_source_spans(), [SourceSpan::of(0, 0, 0, 11)]);

    let paragraph = document.get_last_child().unwrap();
    assert_eq!(*paragraph.get_source_spans(), [SourceSpan::of(1, 0, 12, 4)]);
}

#[test]
fn link_reference_definition_multiple() {
    let arena = Arena::new();
    let doc = parser().parse(&arena, "[foo]: /foo\n[bar]: /bar\n");
    let def1 = doc.get_first_child().unwrap();
    let def2 = doc.get_last_child().unwrap();
    assert_eq!(*def1.get_source_spans(), [SourceSpan::of(0, 0, 0, 11)]);
    assert_eq!(*def2.get_source_spans(), [SourceSpan::of(1, 0, 12, 11)]);
}

#[test]
fn link_reference_definition_with_title() {
    let arena = Arena::new();
    let doc = parser().parse(&arena, "[1]: #not-code \"Text\"\n[foo]: /foo\n");
    let def1 = doc.get_first_child().unwrap();
    let def2 = doc.get_last_child().unwrap();
    assert_eq!(*def1.get_source_spans(), [SourceSpan::of(0, 0, 0, 21)]);
    assert_eq!(*def2.get_source_spans(), [SourceSpan::of(1, 0, 22, 11)]);
}

#[test]
fn link_reference_definition_with_title_invalid() {
    let arena = Arena::new();
    let doc = parser().parse(&arena, "[foo]: /url\n\"title\" ok\n");
    let def = doc.get_first_child().unwrap();
    let paragraph = doc.get_last_child().unwrap();
    assert_eq!(*def.get_source_spans(), [SourceSpan::of(0, 0, 0, 11)]);
    assert_eq!(*paragraph.get_source_spans(), [SourceSpan::of(1, 0, 12, 10)]);
}

#[test]
fn link_reference_definition_heading() {
    // This is probably the trickiest because we have a link reference definition at the start of a paragraph
    // that gets replaced because of a heading. Phew.
    let arena = Arena::new();
    let document = parser().parse(&arena, "[foo]: /url\nHeading\n===\n");

    let link_reference_definition = document.get_first_child().unwrap();
    assert_eq!(*link_reference_definition.get_source_spans(), [SourceSpan::of(0, 0, 0, 11)]);

    let heading = document.get_last_child().unwrap();
    assert_eq!(
        *heading.get_source_spans(),
        [SourceSpan::of(1, 0, 12, 7), SourceSpan::of(2, 0, 20, 3)]
    );
}

#[test]
fn lazy_continuation_lines() {
    // From https://spec.commonmark.org/0.31.2/#example-250
    assert_nested_spans(
        "> > > foo\nbar\n",
        &[
            [SourceSpan::of(0, 0, 0, 9), SourceSpan::of(1, 0, 10, 3)],
            [SourceSpan::of(0, 2, 2, 7), SourceSpan::of(1, 0, 10, 3)],
            [SourceSpan::of(0, 4, 4, 5), SourceSpan::of(1, 0, 10, 3)],
            [SourceSpan::of(0, 6, 6, 3), SourceSpan::of(1, 0, 10, 3)],
        ],
    );

    // Adding one character to the last line
    assert_nested_spans(
        "> > > foo\nbars\n",
        &[
            [SourceSpan::of(0, 0, 0, 9), SourceSpan::of(1, 0, 10, 4)],
            [SourceSpan::of(0, 2, 2, 7), SourceSpan::of(1, 0, 10, 4)],
            [SourceSpan::of(0, 4, 4, 5), SourceSpan::of(1, 0, 10, 4)],
            [SourceSpan::of(0, 6, 6, 3), SourceSpan::of(1, 0, 10, 4)],
        ],
    );

    // From https://spec.commonmark.org/0.31.2/#example-292
    assert_nested_spans(
        "> 1. > Blockquote\ncontinued here.",
        &[
            [SourceSpan::of(0, 0, 0, 17), SourceSpan::of(1, 0, 18, 15)],
            [SourceSpan::of(0, 2, 2, 15), SourceSpan::of(1, 0, 18, 15)],
            [SourceSpan::of(0, 2, 2, 15), SourceSpan::of(1, 0, 18, 15)],
            [SourceSpan::of(0, 5, 5, 12), SourceSpan::of(1, 0, 18, 15)],
            [SourceSpan::of(0, 7, 7, 10), SourceSpan::of(1, 0, 18, 15)],
        ],
    );

    // Lazy continuation line for nested blockquote
    assert_nested_spans(
        "> > foo\n> bar\n",
        &[
            [SourceSpan::of(0, 0, 0, 7), SourceSpan::of(1, 0, 8, 5)],
            [SourceSpan::of(0, 2, 2, 5), SourceSpan::of(1, 2, 10, 3)],
            [SourceSpan::of(0, 4, 4, 3), SourceSpan::of(1, 2, 10, 3)],
        ],
    );
}

#[test]
fn visual_check() {
    assert_visualize(
        "> * foo\n>   bar\n> * baz\n",
        "(> {[* <foo>]})\n(> {[  <bar>]})\n(> {⸢* ⸤baz⸥⸣})\n",
    );
    assert_visualize(
        "> * ```\n>   foo\n>   ```\n",
        "(> {[* <```>]})\n(> {[  <foo>]})\n(> {[  <```>]})\n",
    );
}

#[test]
fn inline_text() {
    assert_inline_spans("foo", |node| node.as_text().is_some(), &[SourceSpan::of(0, 0, 0, 3)]);
    assert_inline_spans("> foo", |node| node.as_text().is_some(), &[SourceSpan::of(0, 2, 2, 3)]);
    assert_inline_spans("* foo", |node| node.as_text().is_some(), &[SourceSpan::of(0, 2, 2, 3)]);

    // SourceSpans should be merged: ` is a separate Text node while inline parsing and gets merged at the end
    assert_inline_spans("foo`bar", |node| node.as_text().is_some(), &[SourceSpan::of(0, 0, 0, 7)]);
    assert_inline_spans("foo[bar", |node| node.as_text().is_some(), &[SourceSpan::of(0, 0, 0, 7)]);
    assert_inline_spans(
        "> foo`bar",
        |node| node.as_text().is_some(),
        &[SourceSpan::of(0, 2, 2, 7)],
    );

    assert_inline_spans(
        "[foo](/url)",
        |node| node.as_text().is_some(),
        &[SourceSpan::of(0, 1, 1, 3)],
    );
    assert_inline_spans("*foo*", |node| node.as_text().is_some(), &[SourceSpan::of(0, 1, 1, 3)]);
}

#[test]
fn inline_heading() {
    assert_inline_spans("# foo", |node| node.as_text().is_some(), &[SourceSpan::of(0, 2, 2, 3)]);
    assert_inline_spans(" # foo", |node| node.as_text().is_some(), &[SourceSpan::of(0, 3, 3, 3)]);
    assert_inline_spans("> # foo", |node| node.as_text().is_some(), &[SourceSpan::of(0, 4, 4, 3)]);
}

#[test]
fn inline_autolink() {
    assert_inline_spans(
        "see <https://example.org>",
        |node| node.as_link().is_some(),
        &[SourceSpan::of(0, 4, 4, 21)],
    );
}

#[test]
fn inline_backslash() {
    assert_inline_spans("\\!", |node| node.as_text().is_some(), &[SourceSpan::of(0, 0, 0, 2)]);
}

#[test]
fn inline_backticks() {
    assert_inline_spans(
        "see `code`",
        |node| node.as_code().is_some(),
        &[SourceSpan::of(0, 4, 4, 6)],
    );
    assert_inline_spans(
        "`multi\nline`",
        |node| node.as_code().is_some(),
        &[SourceSpan::of(0, 0, 0, 6), SourceSpan::of(1, 0, 7, 5)],
    );
    assert_inline_spans("text ```", |node| node.as_text().is_some(), &[SourceSpan::of(0, 0, 0, 8)]);
}

#[test]
fn inline_entity() {
    assert_inline_spans("&amp;", |node| node.as_text().is_some(), &[SourceSpan::of(0, 0, 0, 5)]);
}

#[test]
fn inline_html() {
    assert_inline_spans(
        "hi <strong>there</strong>",
        |node| node.as_html_inline().is_some(),
        &[SourceSpan::of(0, 3, 3, 8)],
    );
}

#[test]
fn links() {
    assert_inline_spans(
        "\n[text](/url)",
        |node| node.as_link().is_some(),
        &[SourceSpan::of(1, 0, 1, 12)],
    );
    assert_inline_spans(
        "\n[text](/url)",
        |node| node.as_text().is_some(),
        &[SourceSpan::of(1, 1, 2, 4)],
    );

    assert_inline_spans(
        "\n[text]\n\n[text]: /url",
        |node| node.as_link().is_some(),
        &[SourceSpan::of(1, 0, 1, 6)],
    );
    assert_inline_spans(
        "\n[text]\n\n[text]: /url",
        |node| node.as_text().is_some(),
        &[SourceSpan::of(1, 1, 2, 4)],
    );
    assert_inline_spans(
        "\n[text][]\n\n[text]: /url",
        |node| node.as_link().is_some(),
        &[SourceSpan::of(1, 0, 1, 8)],
    );
    assert_inline_spans(
        "\n[text][]\n\n[text]: /url",
        |node| node.as_text().is_some(),
        &[SourceSpan::of(1, 1, 2, 4)],
    );
    assert_inline_spans(
        "\n[text][ref]\n\n[ref]: /url",
        |node| node.as_link().is_some(),
        &[SourceSpan::of(1, 0, 1, 11)],
    );
    assert_inline_spans(
        "\n[text][ref]\n\n[ref]: /url",
        |node| node.as_text().is_some(),
        &[SourceSpan::of(1, 1, 2, 4)],
    );
    assert_inline_spans(
        "\n[notalink]",
        |node| node.as_text().is_some(),
        &[SourceSpan::of(1, 0, 1, 10)],
    );
}

#[test]
fn inline_emphasis() {
    assert_inline_spans(
        "\n*hey*",
        |node| node.as_emphasis().is_some(),
        &[SourceSpan::of(1, 0, 1, 5)],
    );
    assert_inline_spans("\n*hey*", |node| node.as_text().is_some(), &[SourceSpan::of(1, 1, 2, 3)]);
    assert_inline_spans(
        "\n**hey**",
        |node| node.as_strong_emphasis().is_some(),
        &[SourceSpan::of(1, 0, 1, 7)],
    );
    assert_inline_spans(
        "\n**hey**",
        |node| node.as_text().is_some(),
        &[SourceSpan::of(1, 2, 3, 3)],
    );

    // This is an interesting one. It renders like this:
    // `<p>*<em>hey</em></p>`
    // The delimiter processor only uses one of the asterisks.
    // So the first Text node should be the `*` at the beginning with the correct span.
    assert_inline_spans("\n**hey*", |node| node.as_text().is_some(), &[SourceSpan::of(1, 0, 1, 1)]);
    assert_inline_spans(
        "\n**hey*",
        |node| node.as_emphasis().is_some(),
        &[SourceSpan::of(1, 1, 2, 5)],
    );

    assert_inline_spans(
        "\n***hey**",
        |node| node.as_text().is_some(),
        &[SourceSpan::of(1, 0, 1, 1)],
    );
    assert_inline_spans(
        "\n***hey**",
        |node| node.as_strong_emphasis().is_some(),
        &[SourceSpan::of(1, 1, 2, 7)],
    );

    let arena = Arena::new();
    let document = inlines_parser().parse(&arena, "*hey**");
    let last_text = document.get_first_child().unwrap().get_last_child().unwrap();
    assert_eq!(*last_text.get_source_spans(), [SourceSpan::of(0, 5, 5, 1)]);
}

#[test]
fn tab_expansion() {
    assert_inline_spans(
        ">\tfoo",
        |node| node.as_block_quote().is_some(),
        &[SourceSpan::of(0, 0, 0, 5)],
    );
    assert_inline_spans(">\tfoo", |node| node.as_text().is_some(), &[SourceSpan::of(0, 2, 2, 3)]);

    assert_inline_spans("a\tb", |node| node.as_text().is_some(), &[SourceSpan::of(0, 0, 0, 3)]);
}

#[test]
fn different_line_terminators() {
    let input = "foo\nbar\rbaz\r\nqux\r\n\r\n> *hi*";
    assert_spans(
        input,
        |node| node.as_paragraph().is_some(),
        &[
            SourceSpan::of(0, 0, 0, 3),
            SourceSpan::of(1, 0, 4, 3),
            SourceSpan::of(2, 0, 8, 3),
            SourceSpan::of(3, 0, 13, 3),
        ],
    );
    assert_spans(input, |node| node.as_block_quote().is_some(), &[SourceSpan::of(5, 0, 20, 6)]);

    assert_inline_spans(input, |node| node.as_emphasis().is_some(), &[SourceSpan::of(5, 2, 22, 4)]);
}

/// Columns, input indexes and lengths are in bytes.
#[test]
fn non_ascii() {
    assert_spans("> ä\n", |node| node.as_paragraph().is_some(), &[SourceSpan::of(0, 2, 2, 2)]);
    assert_inline_spans(
        "😊 *ä*",
        |node| node.as_emphasis().is_some(),
        &[SourceSpan::of(0, 5, 5, 4)],
    );
    assert_inline_spans("`日`b", |node| node.as_text().is_some(), &[SourceSpan::of(0, 5, 5, 1)]);
}

/// The replacement of a `\0` is longer than the `\0`, but the spans are of the source.
#[test]
fn null_character() {
    assert_spans(
        "\0a\0\n\0",
        |node| node.as_paragraph().is_some(),
        &[SourceSpan::of(0, 0, 0, 3), SourceSpan::of(1, 0, 4, 1)],
    );
    assert_inline_spans(
        "\0*a\0*\0",
        |node| node.as_emphasis().is_some(),
        &[SourceSpan::of(0, 1, 1, 4)],
    );
    // The replacement is as much longer as the line terminator is, but the spans of the two lines are not merged
    assert_inline_spans(
        "*\0\r\nb*",
        |node| node.as_emphasis().is_some(),
        &[SourceSpan::of(0, 0, 0, 2), SourceSpan::of(1, 0, 4, 2)],
    );
}

/// Restoring the spans is not limited by the stack size.
#[test]
fn null_character_in_nested_block_quotes() {
    let source = format!("{}\0", ">".repeat(100_000));
    let arena = Arena::new();
    let document = parser().parse(&arena, &source);
    let outer = document.get_first_child().unwrap();
    assert_eq!(*outer.get_source_spans(), [SourceSpan::of(0, 0, 0, 100_001)]);
}

#[track_caller]
fn assert_visualize(source: &str, expected: &str) {
    let arena = Arena::new();
    let doc = parser().parse(&arena, source);
    assert_eq!(source_span_renderer::render_with_line_column(doc, source), expected);
    assert_eq!(source_span_renderer::render_with_input_index(doc, source), expected);
}

/// Checks the last child of the document, that block's last child, and so on.
#[track_caller]
fn assert_nested_spans(input: &str, expected: &[[SourceSpan; 2]]) {
    let arena = Arena::new();
    let mut block = parser().parse(&arena, input);
    for expected in expected {
        block = block.get_last_child().unwrap();
        assert_eq!(*block.get_source_spans(), *expected, "{input:?}");
    }
    assert!(block.as_paragraph().is_some());
}

#[track_caller]
fn assert_spans(input: &str, is_instance: fn(&Node) -> bool, expected: &[SourceSpan]) {
    assert_node_spans(&parser(), input, is_instance, expected);
}

#[track_caller]
fn assert_inline_spans(input: &str, is_instance: fn(&Node) -> bool, expected: &[SourceSpan]) {
    assert_node_spans(&inlines_parser(), input, is_instance, expected);
}

#[track_caller]
fn assert_node_spans(
    parser: &Parser,
    input: &str,
    is_instance: fn(&Node) -> bool,
    expected: &[SourceSpan],
) {
    let arena = Arena::new();
    let node = find_node(parser.parse(&arena, input), is_instance);
    assert_eq!(*node.get_source_spans(), *expected, "{input:?}");
    let document = parser.parse_reader(&arena, input.as_bytes()).unwrap();
    let node = find_node(document, is_instance);
    assert_eq!(*node.get_source_spans(), *expected, "{input:?} from a reader");
}

fn find_node<'a>(root_node: &'a Node<'a>, is_instance: fn(&Node) -> bool) -> &'a Node<'a> {
    let mut nodes = VecDeque::from([root_node]);
    while let Some(node) = nodes.pop_front() {
        if is_instance(node) {
            return node;
        }
        if let Some(first_child) = node.get_first_child() {
            nodes.push_front(first_child);
        }
        if let Some(next) = node.get_next() {
            nodes.push_back(next);
        }
    }
    panic!("Expected to find the node");
}
