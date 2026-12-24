use robusta_commonmark_java::{
    Arena,
    ext::ins::{Ins, InsExtension},
    node::{Delimited, SourceSpan},
    parser::{IncludeSourceSpans, Parser},
};

use crate::common::{html_renderer::HtmlRenderer, ins_html_node_renderer, nodes::as_custom};

#[test]
fn one_plus_is_not_enough() {
    assert_rendering("+foo+", "<p>+foo+</p>\n");
}

#[test]
fn two_pluses_yay() {
    assert_rendering("++foo++", "<p><ins>foo</ins></p>\n");
}

#[test]
fn four_pluses_nope() {
    assert_rendering("foo ++++", "<p>foo ++++</p>\n");
}

#[test]
fn unmatched() {
    assert_rendering("++foo", "<p>++foo</p>\n");
    assert_rendering("foo++", "<p>foo++</p>\n");
}

#[test]
fn three_inner_three() {
    assert_rendering("+++foo+++", "<p>+<ins>foo</ins>+</p>\n");
}

#[test]
fn two_inner_three() {
    assert_rendering("++foo+++", "<p><ins>foo</ins>+</p>\n");
}

#[test]
fn pluses_inside() {
    assert_rendering("++foo+bar++", "<p><ins>foo+bar</ins></p>\n");
    assert_rendering("++foo++bar++", "<p><ins>foo</ins>bar++</p>\n");
    assert_rendering("++foo+++bar++", "<p><ins>foo</ins>+bar++</p>\n");
    assert_rendering("++foo++++bar++", "<p><ins>foo</ins><ins>bar</ins></p>\n");
    assert_rendering("++foo+++++bar++", "<p><ins>foo</ins>+<ins>bar</ins></p>\n");
    assert_rendering("++foo++++++bar++", "<p><ins>foo</ins>++<ins>bar</ins></p>\n");
    assert_rendering("++foo+++++++bar++", "<p><ins>foo</ins>+++<ins>bar</ins></p>\n");
}

#[test]
fn ins_whole_paragraph_with_other_delimiters() {
    assert_rendering(
        "++Paragraph with *emphasis* and __strong emphasis__++",
        "<p><ins>Paragraph with <em>emphasis</em> and <strong>strong emphasis</strong></ins></p>\n",
    );
}

#[test]
fn inside_block_quote() {
    assert_rendering(
        "> underline ++that++",
        "<blockquote>\n<p>underline <ins>that</ins></p>\n</blockquote>\n",
    );
}

#[test]
fn delimited() {
    let arena = Arena::new();
    let parser = Parser::builder().extensions([&InsExtension::create() as _]).build();
    let document = parser.parse(&arena, "++foo++");
    let ins = document.get_first_child().unwrap().get_first_child().unwrap();
    let ins = as_custom::<Ins>(ins).unwrap();
    assert_eq!(ins.get_opening_delimiter(), Some("++"));
    assert_eq!(ins.get_closing_delimiter(), Some("++"));
}

#[test]
fn source_spans() {
    let arena = Arena::new();
    let parser = Parser::builder()
        .extensions([&InsExtension::create() as _])
        .include_source_spans(IncludeSourceSpans::BlocksAndInlines)
        .build();

    let document = parser.parse(&arena, "hey ++there++\n");
    let block = document.get_first_child().unwrap();
    let ins = block.get_last_child().unwrap();
    assert_eq!(*ins.get_source_spans(), [SourceSpan::of(0, 4, 4, 9)]);
}

#[track_caller]
fn assert_rendering(source: &str, expected: &str) {
    let arena = Arena::new();
    let parser = Parser::builder().extensions([&InsExtension::create() as _]).build();
    let renderer = HtmlRenderer {
        custom_node_renderer: Some(ins_html_node_renderer::render),
        ..HtmlRenderer::default()
    };
    let html = renderer.render(parser.parse(&arena, source));
    assert_eq!(html, expected, "{source:?}");
}
