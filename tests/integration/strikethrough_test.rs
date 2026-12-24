use robusta_commonmark_java::{
    Arena,
    ext::gfm::strikethrough::{Strikethrough, StrikethroughExtension},
    node::{Delimited, SourceSpan, Text},
    parser::{
        IncludeSourceSpans, Parser,
        delimiter::{DelimiterProcessor, DelimiterRun},
    },
};

use crate::common::{
    html_renderer::HtmlRenderer, nodes::as_custom, strikethrough_html_node_renderer,
};

#[test]
fn one_tilde_is_enough() {
    assert_rendering("~foo~", "<p><del>foo</del></p>\n");
}

#[test]
fn two_tildes_works_too() {
    assert_rendering("~~foo~~", "<p><del>foo</del></p>\n");
}

#[test]
fn four_tildes_nope() {
    assert_rendering("foo ~~~~", "<p>foo ~~~~</p>\n");
}

#[test]
fn unmatched() {
    assert_rendering("~~foo", "<p>~~foo</p>\n");
    assert_rendering("foo~~", "<p>foo~~</p>\n");
}

#[test]
fn three_inner_three() {
    assert_rendering("a ~~~foo~~~", "<p>a ~~~foo~~~</p>\n");
}

#[test]
fn two_inner_three() {
    assert_rendering("~~foo~~~", "<p>~~foo~~~</p>\n");
}

#[test]
fn tildes_inside() {
    assert_rendering("~~foo~bar~~", "<p><del>foo~bar</del></p>\n");
    assert_rendering("~~foo~~bar~~", "<p><del>foo</del>bar~~</p>\n");
    assert_rendering("~~foo~~~bar~~", "<p><del>foo~~~bar</del></p>\n");
    assert_rendering("~~foo~~~~bar~~", "<p><del>foo~~~~bar</del></p>\n");
    assert_rendering("~~foo~~~~~bar~~", "<p><del>foo~~~~~bar</del></p>\n");
    assert_rendering("~~foo~~~~~~bar~~", "<p><del>foo~~~~~~bar</del></p>\n");
}

#[test]
fn strikethrough_whole_paragraph_with_other_delimiters() {
    assert_rendering(
        "~~Paragraph with *emphasis* and __strong emphasis__~~",
        "<p><del>Paragraph with <em>emphasis</em> and <strong>strong emphasis</strong></del></p>\n",
    );
}

#[test]
fn inside_block_quote() {
    assert_rendering(
        "> strike ~~that~~",
        "<blockquote>\n<p>strike <del>that</del></p>\n</blockquote>\n",
    );
}

#[test]
fn delimited() {
    let arena = Arena::new();
    let parser = Parser::builder().extensions([&StrikethroughExtension::create() as _]).build();
    let document = parser.parse(&arena, "~~foo~~");
    let strikethrough = document.get_first_child().unwrap().get_first_child().unwrap();
    let strikethrough = as_custom::<Strikethrough>(strikethrough).unwrap();
    assert_eq!(strikethrough.get_opening_delimiter(), Some("~~"));
    assert_eq!(strikethrough.get_closing_delimiter(), Some("~~"));
}

#[test]
fn require_two_tildes_option() {
    let parser = Parser::builder()
        .extensions([&StrikethroughExtension::builder().require_two_tildes(true).build() as _])
        .custom_delimiter_processor(SubscriptDelimiterProcessor)
        .build();
    assert_eq!(render(&parser, "~foo~ ~~bar~~"), "<p>(sub)foo(/sub) <del>bar</del></p>\n");
}

#[test]
fn source_spans() {
    let arena = Arena::new();
    let parser = Parser::builder()
        .extensions([&StrikethroughExtension::create() as _])
        .include_source_spans(IncludeSourceSpans::BlocksAndInlines)
        .build();

    let document = parser.parse(&arena, "hey ~~there~~\n");
    let block = document.get_first_child().unwrap();
    let strikethrough = block.get_last_child().unwrap();
    assert_eq!(*strikethrough.get_source_spans(), [SourceSpan::of(0, 4, 4, 9)]);
}

#[track_caller]
fn assert_rendering(source: &str, expected: &str) {
    let parser = Parser::builder().extensions([&StrikethroughExtension::create() as _]).build();
    assert_eq!(render(&parser, source), expected, "{source:?}");
}

fn render(parser: &Parser, source: &str) -> String {
    let arena = Arena::new();
    let renderer = HtmlRenderer {
        custom_node_renderer: Some(strikethrough_html_node_renderer::render),
        ..HtmlRenderer::default()
    };
    renderer.render(parser.parse(&arena, source))
}

struct SubscriptDelimiterProcessor;

impl DelimiterProcessor for SubscriptDelimiterProcessor {
    fn get_opening_character(&self) -> char {
        '~'
    }

    fn get_closing_character(&self) -> char {
        '~'
    }

    fn get_min_length(&self) -> usize {
        1
    }

    fn process<'a>(
        &self,
        arena: &'a Arena<'a>,
        opening_run: &dyn DelimiterRun<'a>,
        closing_run: &dyn DelimiterRun<'a>,
    ) -> usize {
        opening_run.get_opener().insert_after(arena.alloc(Text::new("(sub)")));
        closing_run.get_closer().insert_before(arena.alloc(Text::new("(/sub)")));
        1
    }
}
