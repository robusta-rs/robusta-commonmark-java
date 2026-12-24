use robusta_commonmark_java::{
    Arena,
    node::{CustomNode, Node, NodeData},
    parser::{
        Parser,
        beta::{InlineContentParser, InlineContentParserFactory, InlineParserState, ParsedInline},
    },
    text::AsciiMatcher,
};

use crate::common::nodes::{as_custom, find};

#[test]
fn custom_inline_content_parser() {
    let arena = Arena::new();
    let parser =
        Parser::builder().custom_inline_content_parser_factory(DollarInlineParserFactory).build();
    let doc = parser.parse(&arena, "Test: $hey *there*$ $you$\n\n# Heading $heading$\n");
    let inline1 = find(doc, as_custom::<DollarInline>).unwrap();
    assert_eq!(inline1.literal, "hey *there*");

    let inline2 = doc.get_first_child().unwrap().get_last_child().unwrap();
    let inline2 = as_custom::<DollarInline>(inline2).unwrap();
    assert_eq!(inline2.literal, "you");

    let heading = find(doc, |node| node.as_heading().map(|_| node)).unwrap();
    let inline3 = as_custom::<DollarInline>(heading.get_last_child().unwrap()).unwrap();
    assert_eq!(inline3.literal, "heading");

    // Parser is created for each inline snippet, which is why the index resets for the second snippet.
    assert_eq!(inline1.index, 0);
    assert_eq!(inline2.index, 1);
    assert_eq!(inline3.index, 0);
}

#[test]
fn bang_inline_content_parser() {
    // See if using ! for a custom inline content parser works.
    // ![] is used for images, but if it's not followed by a [, it should be possible to parse it differently.
    let arena = Arena::new();
    let parser =
        Parser::builder().custom_inline_content_parser_factory(BangInlineParserFactory).build();
    let doc = parser.parse(&arena, "![image](url) !notimage");
    let image = find(doc, |node| node.as_image().map(|_| node)).unwrap();
    assert_eq!(image.as_image().unwrap().get_destination(), "url");
    let space = image.get_next().unwrap();
    assert_eq!(space.as_text().unwrap().get_literal(), " ");
    let bang = space.get_next().unwrap();
    assert!(as_custom::<BangInline>(bang).is_some());
    assert_eq!(bang.get_next().unwrap().as_text().unwrap().get_literal(), "notimage");
}

#[test]
fn backward_search_inline_content_parser() {
    let arena = Arena::new();
    let parser = Parser::builder()
        .custom_inline_content_parser_factory(DestinationInlineParserFactory)
        .build();
    let find_inline = |doc| find(doc, |node| as_custom::<DestinationInline>(node).map(|_| node));
    let destination = |node| as_custom::<DestinationInline>(node).unwrap().destination.as_str();
    let literal =
        |node: Option<&Node<'_>>| node.unwrap().as_text().unwrap().get_literal().to_string();

    let doc = parser.parse(&arena, "img(a-link) more text");
    let inline = find_inline(doc).unwrap();
    assert_eq!(literal(inline.get_previous()), "img");
    assert_eq!(destination(inline), "a-link");
    assert_eq!(literal(inline.get_next()), " more text");

    let doc = parser.parse(&arena, "img(a-link-)more-text) more text");
    let inline = find_inline(doc).unwrap();
    assert_eq!(literal(inline.get_previous()), "img");
    assert_eq!(destination(inline), "a-link-)more-text");
    assert_eq!(literal(inline.get_next()), " more text");

    let doc = parser.parse(&arena, "img(a-link-)more-text)");
    let inline = find_inline(doc).unwrap();
    assert_eq!(destination(inline), "a-link-)more-text");
    assert!(inline.get_next().is_none());

    let doc = parser.parse(&arena, "img() more text");
    let inline = find_inline(doc).unwrap();
    assert_eq!(destination(inline), "");
    assert_eq!(literal(inline.get_next()), " more text");

    let doc = parser.parse(&arena, "img(not-a-link more text");
    assert!(find_inline(doc).is_none());
    assert_eq!(
        literal(doc.get_first_child().unwrap().get_first_child()),
        "img(not-a-link more text"
    );

    // The ')' before the saved opening position is outside the inclusive bound.
    let doc = parser.parse(&arena, "before)img(not-a-link more text");
    assert!(find_inline(doc).is_none());
    assert_eq!(
        literal(doc.get_first_child().unwrap().get_first_child()),
        "before)img(not-a-link more text"
    );
}

struct DollarInline {
    literal: String,
    index: usize,
}

impl CustomNode for DollarInline {}

struct DollarInlineParser {
    index: usize,
}

impl InlineContentParser for DollarInlineParser {
    fn try_parse<'a>(
        &mut self,
        inline_parser_state: &mut dyn InlineParserState<'a>,
    ) -> Option<ParsedInline<'a>> {
        let arena = inline_parser_state.arena();
        let scanner = inline_parser_state.scanner();
        scanner.next();
        let pos = scanner.position();

        if scanner.find('$').is_none() {
            return ParsedInline::none();
        }
        let literal = scanner.get_source(pos, scanner.position()).get_content().into_owned();
        scanner.next();
        let node = DollarInline { literal, index: self.index };
        self.index += 1;
        ParsedInline::of(custom_node(arena, node), scanner.position())
    }
}

struct DollarInlineParserFactory;

impl InlineContentParserFactory for DollarInlineParserFactory {
    fn get_trigger_characters(&self) -> &[char] {
        &['$']
    }

    fn create(&self) -> Box<dyn InlineContentParser> {
        Box::new(DollarInlineParser { index: 0 })
    }
}

/// Custom image-like syntax `(destination)` whose destination may itself contain `)`. The closer is the last `)` before
/// whitespace or the end of input, and it must not be before the opening parenthesis.
struct DestinationInline {
    destination: String,
}

impl CustomNode for DestinationInline {}

struct DestinationInlineParser;

impl InlineContentParser for DestinationInlineParser {
    fn try_parse<'a>(
        &mut self,
        inline_parser_state: &mut dyn InlineParserState<'a>,
    ) -> Option<ParsedInline<'a>> {
        let whitespace = AsciiMatcher::builder().any_of(" \t\n\x0B\x0C\r".chars()).build();
        let arena = inline_parser_state.arena();
        let scanner = inline_parser_state.scanner();
        scanner.next();
        let content_start = scanner.position();
        scanner.find_matcher(&whitespace);
        if scanner.find_prev(')', content_start).is_none() {
            return ParsedInline::none();
        }
        let destination =
            scanner.get_source(content_start, scanner.position()).get_content().into_owned();
        scanner.next();
        ParsedInline::of(custom_node(arena, DestinationInline { destination }), scanner.position())
    }
}

struct DestinationInlineParserFactory;

impl InlineContentParserFactory for DestinationInlineParserFactory {
    fn get_trigger_characters(&self) -> &[char] {
        &['(']
    }

    fn create(&self) -> Box<dyn InlineContentParser> {
        Box::new(DestinationInlineParser)
    }
}

struct BangInline;

impl CustomNode for BangInline {}

struct BangInlineParser;

impl InlineContentParser for BangInlineParser {
    fn try_parse<'a>(
        &mut self,
        inline_parser_state: &mut dyn InlineParserState<'a>,
    ) -> Option<ParsedInline<'a>> {
        let arena = inline_parser_state.arena();
        let scanner = inline_parser_state.scanner();
        scanner.next();
        ParsedInline::of(custom_node(arena, BangInline), scanner.position())
    }
}

struct BangInlineParserFactory;

impl InlineContentParserFactory for BangInlineParserFactory {
    fn get_trigger_characters(&self) -> &[char] {
        &['!']
    }

    fn create(&self) -> Box<dyn InlineContentParser> {
        Box::new(BangInlineParser)
    }
}

fn custom_node<'a, T: CustomNode>(arena: &'a Arena<'a>, node: T) -> &'a Node<'a> {
    arena.alloc(NodeData::CustomNode(Box::new(node)))
}
