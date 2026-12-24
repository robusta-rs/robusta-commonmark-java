use std::rc::Rc;

use robusta_commonmark_java::{
    Arena,
    node::{CustomBlock, Node, NodeData, SourceSpan},
    parser::{
        IncludeSourceSpans, InlineParser, Parser, SourceLines,
        block::{
            AbstractBlockParser, BlockContinue, BlockParserFactory, BlockStart, MatchedBlockParser,
            ParserState,
        },
    },
};

use crate::common::nodes::{as_custom, get_children};

#[test]
fn custom_block_parser_factory() {
    let parser = Parser::builder().custom_block_parser_factory(DashBlockParserFactory).build();

    // The dashes would normally be a ThematicBreak
    let arena = Arena::new();
    let doc = parser.parse(&arena, "hey\n\n---\n");

    let first = doc.get_first_child().unwrap();
    assert!(first.as_paragraph().is_some());
    assert_eq!(first.get_first_child().unwrap().as_text().unwrap().get_literal(), "hey");
    assert!(as_custom::<DashBlock>(doc.get_last_child().unwrap()).is_some());
}

#[test]
fn replace_active_block_parser() {
    let parser = Parser::builder()
        .custom_block_parser_factory(StarHeadingBlockParserFactory)
        .include_source_spans(IncludeSourceSpans::BlocksAndInlines)
        .build();

    let arena = Arena::new();
    let doc = parser.parse(&arena, "a\nbc\n***\n");

    let heading = doc.get_first_child().unwrap();
    assert!(as_custom::<StarHeading>(heading).is_some());
    assert!(heading.get_next().is_none());
    let [a, _, bc] = get_children(heading)[..] else {
        panic!("Expected three nodes");
    };
    assert_eq!(a.as_text().unwrap().get_literal(), "a");
    assert_eq!(bc.as_text().unwrap().get_literal(), "bc");

    assert_eq!(
        *heading.get_source_spans(),
        [SourceSpan::of(0, 0, 0, 1), SourceSpan::of(1, 0, 2, 2), SourceSpan::of(2, 0, 5, 3)]
    );
    assert_eq!(*a.get_source_spans(), [SourceSpan::of(0, 0, 0, 1)]);
    assert_eq!(*bc.get_source_spans(), [SourceSpan::of(1, 0, 2, 2)]);
}

#[test]
fn replace_active_block_parser_after_link_reference_definition_with_unclosed_title() {
    let parser = Parser::builder()
        .custom_block_parser_factory(StarHeadingBlockParserFactory)
        .include_source_spans(IncludeSourceSpans::BlocksAndInlines)
        .build();

    let arena = Arena::new();
    let doc = parser.parse(&arena, "[foo]: /url\n\"title\n***\n");

    let def = doc.get_first_child().unwrap();
    let definition = def.as_link_reference_definition().unwrap();
    assert_eq!(definition.get_label(), "foo");
    assert_eq!(definition.get_destination(), "/url");
    assert_eq!(definition.get_title(), None);
    assert_eq!(*def.get_source_spans(), [SourceSpan::of(0, 0, 0, 11)]);

    let heading = def.get_next().unwrap();
    assert!(as_custom::<StarHeading>(heading).is_some());
    assert!(heading.get_next().is_none());
    let text = heading.get_first_child().unwrap();
    assert_eq!(text.as_text().unwrap().get_literal(), "\"title");
    assert!(text.get_next().is_none());
    assert_eq!(
        *heading.get_source_spans(),
        [SourceSpan::of(1, 0, 12, 6), SourceSpan::of(2, 0, 19, 3)]
    );
    assert_eq!(*text.get_source_spans(), [SourceSpan::of(1, 0, 12, 6)]);
}

struct DashBlock;

impl CustomBlock for DashBlock {}

struct DashBlockParser<'a> {
    dash: &'a Node<'a>,
}

impl<'a> AbstractBlockParser<'a> for DashBlockParser<'a> {
    fn get_block(&self) -> &'a Node<'a> {
        self.dash
    }

    fn try_continue(&self, _parser_state: &dyn ParserState<'a>) -> Option<BlockContinue> {
        BlockContinue::none()
    }
}

struct DashBlockParserFactory;

impl BlockParserFactory for DashBlockParserFactory {
    fn try_start<'a>(
        &self,
        state: &dyn ParserState<'a>,
        _matched_block_parser: &dyn MatchedBlockParser<'a>,
    ) -> Option<BlockStart<'a>> {
        if state.get_line().get_content() == "---" {
            let dash = state.arena().alloc(NodeData::CustomBlock(Box::new(DashBlock)));
            return Some(BlockStart::of(vec![Rc::new(DashBlockParser { dash })]));
        }
        BlockStart::none()
    }
}

struct StarHeading;

impl CustomBlock for StarHeading {}

struct StarHeadingBlockParser<'a> {
    content: SourceLines<'a>,
    heading: &'a Node<'a>,
}

impl<'a> AbstractBlockParser<'a> for StarHeadingBlockParser<'a> {
    fn get_block(&self) -> &'a Node<'a> {
        self.heading
    }

    fn try_continue(&self, _parser_state: &dyn ParserState<'a>) -> Option<BlockContinue> {
        BlockContinue::none()
    }

    fn parse_inlines(&self, inline_parser: &mut dyn InlineParser<'a>) {
        inline_parser.parse(self.content.clone(), self.heading);
    }
}

struct StarHeadingBlockParserFactory;

impl BlockParserFactory for StarHeadingBlockParserFactory {
    #[expect(deprecated)]
    fn try_start<'a>(
        &self,
        state: &dyn ParserState<'a>,
        matched_block_parser: &dyn MatchedBlockParser<'a>,
    ) -> Option<BlockStart<'a>> {
        let content = matched_block_parser.get_paragraph_lines();
        if state.get_line().get_content().starts_with("***") {
            let heading = state.arena().alloc(NodeData::CustomBlock(Box::new(StarHeading)));
            let block_parser = StarHeadingBlockParser { content: content.clone(), heading };
            Some(BlockStart::of(vec![Rc::new(block_parser)]).replace_active_block_parser())
        } else {
            BlockStart::none()
        }
    }
}
