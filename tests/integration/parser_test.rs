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

fn first_text<'a>(mut n: &'a Node<'a>) -> &'a str {
    loop {
        if let Some(text) = n.as_text() {
            return text.get_literal();
        }
        n = n.get_first_child().unwrap();
    }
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
