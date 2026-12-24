use std::thread;

use robusta_commonmark_java::{
    Arena,
    node::{Node, ThematicBreak},
    parser::{
        BlockType, InlineParser, InlineParserContext, InlineParserFactory, Parser, SourceLines,
    },
};

use crate::common::{html_renderer::HtmlRenderer, read_fixture, render};

#[test]
fn io_reader_test() {
    let spec = read_fixture("spec.txt");
    let arena = Arena::new();
    let document1 = Parser::builder().build().parse_reader(&arena, spec.as_bytes()).unwrap();
    assert_eq!(HtmlRenderer::default().render(document1), render(&spec));
}

#[test]
fn enabled_block_types() {
    let given = "# heading 1\n\nnot a heading";
    let is_heading = |parser: Parser| {
        let arena = Arena::new();
        parser.parse(&arena, given).get_first_child().unwrap().as_heading().is_some()
    };

    assert!(is_heading(Parser::builder().build())); // all core parsers by default

    let headers_only = [BlockType::Heading];
    assert!(is_heading(Parser::builder().enabled_block_types(headers_only).build()));

    let no_core_types = [];
    assert!(!is_heading(Parser::builder().enabled_block_types(no_core_types).build()));
}

#[test]
fn indentation() {
    let given = " - 1 space\n   - 3 spaces\n     - 5 spaces\n\t - tab + space";
    let arena = Arena::new();
    let document = Parser::builder().build().parse(&arena, given);

    let list = document.get_first_child().unwrap(); // first level list
    assert!(list.as_bullet_list().is_some());
    let item = list.get_first_child().unwrap();
    assert!(item.get_next().is_none(), "expect one child");
    assert_eq!(first_text(item), "1 space");

    let list = item.get_last_child().unwrap(); // second level list
    let item = list.get_first_child().unwrap();
    assert!(item.get_next().is_none(), "expect one child");
    assert_eq!(first_text(item), "3 spaces");

    let list = item.get_last_child().unwrap(); // third level list
    let item = list.get_first_child().unwrap();
    assert_eq!(first_text(item), "5 spaces");
    assert_eq!(first_text(item.get_next().unwrap()), "tab + space");
}

#[test]
fn inline_parser() {
    let parser = Parser::builder().inline_parser_factory(FakeInlineParserFactory).build();
    let input = "**bold** **bold** ~~strikethrough~~";

    let arena = Arena::new();
    let paragraph = parser.parse(&arena, input).get_first_child().unwrap();
    assert!(paragraph.get_first_child().unwrap().as_thematic_break().is_some());
}

#[test]
fn threading() {
    let parser = Parser::builder().build();
    let spec = read_fixture("spec.txt");
    let expected_rendering = render(&spec);

    // Parse in parallel using the same Parser instance.
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..10 {
                    let arena = Arena::new();
                    let rendering = HtmlRenderer::default().render(parser.parse(&arena, &spec));
                    assert_eq!(rendering, expected_rendering);
                }
            });
        }
    });
}

#[test]
fn max_open_block_parsers_is_opt_in() {
    let arena = Arena::new();
    let source = alternating_nested_list(9);
    let document = Parser::builder().build().parse(&arena, &source);

    assert_eq!(render_text(deepest_structured_paragraph(document, 9)), "level9");
}

#[test]
fn max_open_block_parsers_preserves_seven_logical_list_levels_at_seventeen_blocks() {
    let arena = Arena::new();
    let source = alternating_nested_list(7);
    let document = Parser::builder().max_open_block_parsers(17).build().parse(&arena, &source);

    assert_eq!(render_text(deepest_structured_paragraph(document, 7)), "level7");
}

#[test]
fn max_open_block_parsers_preserves_eight_logical_list_levels_at_seventeen_blocks() {
    let arena = Arena::new();
    let source = alternating_nested_list(8);
    let document = Parser::builder().max_open_block_parsers(17).build().parse(&arena, &source);

    assert_eq!(render_text(deepest_structured_paragraph(document, 8)), "level8");
}

#[test]
fn max_open_block_parsers_degrades_the_ninth_logical_list_level_to_plain_text() {
    let arena = Arena::new();
    let source = alternating_nested_list(9);
    let document = Parser::builder().max_open_block_parsers(17).build().parse(&arena, &source);
    let deepest_paragraph = deepest_structured_paragraph(document, 8);

    assert_eq!(render_text(deepest_paragraph), "level8\n- level9");
    assert!(deepest_paragraph.get_next().is_none());
}

#[test]
fn max_open_block_parsers_also_limits_mixed_list_and_block_quote_nesting() {
    let arena = Arena::new();
    let source = "- level1\n  > level2\n  > > level3\n  > > > level4";
    let document = Parser::builder().max_open_block_parsers(5).build().parse(&arena, source);

    let list_block = document.get_first_child().unwrap();
    assert!(list_block.as_bullet_list().is_some());

    let list_item = list_block.get_first_child().unwrap();
    let block_quote1 = list_item.get_last_child().unwrap();
    assert!(block_quote1.as_block_quote().is_some());

    let block_quote2 = block_quote1.get_last_child().unwrap();
    assert!(block_quote2.as_block_quote().is_some());

    let deepest_paragraph = block_quote2.get_last_child().unwrap();
    assert!(deepest_paragraph.as_paragraph().is_some());
    assert_eq!(render_text(deepest_paragraph), "level3\n&gt; level4");
    assert!(deepest_paragraph.get_next().is_none());
}

#[test]
fn max_inline_nesting_limits_emphasis_nesting_depth() {
    let arena = Arena::new();
    let source = format!("{0}x{0}", "*".repeat(20));
    let document = Parser::builder().max_inline_nesting(3).build().parse(&arena, &source);

    let paragraph = document.get_first_child().unwrap();
    assert!(paragraph.as_paragraph().is_some());

    // Leftover, un-nested delimiters remain as literal text either side.
    let first_child = paragraph.get_first_child().unwrap();
    assert_eq!(first_child.as_text().unwrap().get_literal(), "*".repeat(14));
    let last_child = paragraph.get_last_child().unwrap();
    assert_eq!(last_child.as_text().unwrap().get_literal(), "*".repeat(14));

    // Nesting itself is capped at the configured depth.
    let mut depth = 0;
    let mut node = first_child.get_next().unwrap();
    while node.as_strong_emphasis().is_some() {
        depth += 1;
        node = node.get_first_child().unwrap();
    }
    assert_eq!(depth, 3);
    assert_eq!(node.as_text().unwrap().get_literal(), "x");
}

#[test]
fn max_inline_nesting_zero_treats_all_inline_structure_as_text() {
    assert_eq!(render_with_max_inline_nesting(0, "*a*"), "<p>*a*</p>\n");
    assert_eq!(render_with_max_inline_nesting(0, "[a](u)"), "<p>[a](u)</p>\n");
    assert_eq!(render_with_max_inline_nesting(0, "![a](u)"), "<p>![a](u)</p>\n");
}

#[test]
fn max_inline_nesting_treats_brackets_over_limit_as_text() {
    // The inner image is within the limit; the outer one would nest a level deeper, so its brackets are treated as plain
    // text.
    assert_eq!(
        render_with_max_inline_nesting(1, "![![a](u)](v)"),
        "<p>![<img src=\"u\" alt=\"a\" />](v)</p>\n"
    );
}

#[test]
fn max_inline_nesting_can_be_exceeded_by_one_level_inside_brackets() {
    // The limit is checked when the closing bracket is parsed, but emphasis inside the brackets is only processed after
    // that, so it isn't counted for the link itself (only for anything wrapping the link). That means brackets can exceed
    // the limit by one level: documenting, not prescribing, this behavior. Note the asymmetry with emphasis on the
    // outside, where the link's depth is visible and the emphasis is treated as text.
    assert_eq!(
        render_with_max_inline_nesting(1, "[*a*](u)"),
        "<p><a href=\"u\"><em>a</em></a></p>\n"
    );
    assert_eq!(render_with_max_inline_nesting(1, "*[a](u)*"), "<p>*<a href=\"u\">a</a>*</p>\n");
}

#[test]
fn deeply_nested_inline_does_not_overflow_parsing() {
    // Deeply nested inline emphasis previously overflowed the stack during inline post-processing:
    // merge_child_text_nodes recursed once per nesting level. Parsing must complete without a stack overflow.
    // max_inline_nesting is disabled here (it would otherwise cap nesting depth) since this test is specifically about
    // the text-merging step, not about the nesting limit itself.
    let arena = Arena::new();
    let source = format!("{0}x{0}", "*".repeat(50_000));
    let document = Parser::builder().max_inline_nesting(usize::MAX).build().parse(&arena, &source);

    // Confirm the tree really is deeply nested, descending iteratively (no recursion).
    let mut nesting = 0;
    let mut node = document;
    while let Some(first_child) = node.get_first_child() {
        nesting += 1;
        node = first_child;
    }
    assert!(nesting > 1000, "{nesting}");
}

fn render_with_max_inline_nesting(max_inline_nesting: usize, source: &str) -> String {
    let arena = Arena::new();
    let parser = Parser::builder().max_inline_nesting(max_inline_nesting).build();
    HtmlRenderer::default().render(parser.parse(&arena, source))
}

fn first_text<'a>(mut n: &'a Node<'a>) -> &'a str {
    loop {
        if let Some(text) = n.as_text() {
            return text.get_literal();
        }
        n = n.get_first_child().unwrap();
    }
}

fn deepest_structured_paragraph<'a>(document: &'a Node<'a>, levels: usize) -> &'a Node<'a> {
    let mut node = document.get_first_child().unwrap();
    for _ in 1..levels {
        assert!(node.as_list_block().is_some());
        node = node.get_first_child().unwrap().get_last_child().unwrap();
    }
    assert!(node.as_list_block().is_some());
    let paragraph = node.get_first_child().unwrap().get_first_child().unwrap();
    assert!(paragraph.as_paragraph().is_some());
    paragraph
}

fn render_text<'a>(paragraph: &'a Node<'a>) -> String {
    let mut html = String::new();
    HtmlRenderer::default().render_children(paragraph, &mut html);
    html
}

fn alternating_nested_list(levels: usize) -> String {
    let mut indent = 0;
    let mut lines = Vec::new();
    for level in 1..=levels {
        let marker = if level % 2 == 0 { "1. " } else { "- " };
        lines.push(format!("{:indent$}{marker}level{level}", ""));
        indent += marker.len();
    }
    lines.join("\n")
}

struct FakeInlineParser<'a> {
    arena: &'a Arena<'a>,
}

impl<'a> InlineParser<'a> for FakeInlineParser<'a> {
    fn parse(&mut self, _lines: SourceLines<'a>, node: &'a Node<'a>) {
        node.append_child(self.arena.alloc(ThematicBreak::default()));
    }
}

struct FakeInlineParserFactory;

impl InlineParserFactory for FakeInlineParserFactory {
    fn create<'c, 'a: 'c>(
        &'c self,
        inline_parser_context: &'c dyn InlineParserContext<'a>,
    ) -> Box<dyn InlineParser<'a> + 'c> {
        Box::new(FakeInlineParser { arena: inline_parser_context.arena() })
    }
}
