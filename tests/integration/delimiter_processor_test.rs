use robusta_commonmark_java::{
    Arena,
    node::{CustomNode, Node, NodeData, Text},
    parser::{
        Parser,
        delimiter::{DelimiterProcessor, DelimiterRun},
    },
};

use crate::common::{html_renderer::HtmlRenderer, nodes::get_children};

#[test]
fn delimiter_processor_with_invalid_delimiter_use() {
    let parser = Parser::builder().custom_delimiter_processor(CustomDelimiterProcessor).build();
    assert_eq!(render(&parser, ":test:"), "<p>:test:</p>\n");
}

#[test]
fn asymmetric_delimiter() {
    let parser = Parser::builder().custom_delimiter_processor(AsymmetricDelimiterProcessor).build();
    let assert_rendering =
        |source, expected: &str| assert_eq!(render(&parser, source), expected, "{source:?}");
    assert_rendering("{foo} bar", "<p>FOO bar</p>\n");
    assert_rendering("f{oo ba}r", "<p>fOO BAr</p>\n");
    assert_rendering("{{foo} bar", "<p>{FOO bar</p>\n");
    assert_rendering("{foo}} bar", "<p>FOO} bar</p>\n");
    assert_rendering("{{foo} bar}", "<p>FOO BAR</p>\n");
    assert_rendering("{foo bar", "<p>{foo bar</p>\n");
    assert_rendering("foo} bar", "<p>foo} bar</p>\n");
    assert_rendering("}foo} bar", "<p>}foo} bar</p>\n");
    assert_rendering("{foo{ bar", "<p>{foo{ bar</p>\n");
    assert_rendering("}foo{ bar", "<p>}foo{ bar</p>\n");
    assert_rendering("{} {foo}", "<p> FOO</p>\n");
}

#[test]
fn multiple_delimiters_with_different_lengths() {
    let parser = Parser::builder()
        .custom_delimiter_processor(OneDelimiterProcessor)
        .custom_delimiter_processor(TwoDelimiterProcessor)
        .build();
    assert_eq!(render(&parser, "+one+ ++two++"), "<p>(1)one(/1) (2)two(/2)</p>\n");
    assert_eq!(render(&parser, "+++both+++"), "<p>(1)(2)both(/2)(/1)</p>\n");
}

#[test]
#[should_panic(expected = "Cannot add two delimiter processors")]
fn multiple_delimiters_with_same_length_conflict() {
    let _ = Parser::builder()
        .custom_delimiter_processor(OneDelimiterProcessor)
        .custom_delimiter_processor(OneDelimiterProcessor)
        .build();
}

fn render(parser: &Parser, source: &str) -> String {
    let arena = Arena::new();
    let renderer = HtmlRenderer {
        custom_node_renderer: Some(render_upper_case_node),
        ..HtmlRenderer::default()
    };
    renderer.render(parser.parse(&arena, source))
}

/// Uses no delimiters. A negative number, which commonmark-java's test also returns, does not fit the return type.
struct CustomDelimiterProcessor;

impl DelimiterProcessor for CustomDelimiterProcessor {
    fn get_opening_character(&self) -> char {
        ':'
    }

    fn get_closing_character(&self) -> char {
        ':'
    }

    fn get_min_length(&self) -> usize {
        1
    }

    fn process<'a>(
        &self,
        _arena: &'a Arena<'a>,
        _opening_run: &dyn DelimiterRun<'a>,
        _closing_run: &dyn DelimiterRun<'a>,
    ) -> usize {
        0
    }
}

struct AsymmetricDelimiterProcessor;

impl DelimiterProcessor for AsymmetricDelimiterProcessor {
    fn get_opening_character(&self) -> char {
        '{'
    }

    fn get_closing_character(&self) -> char {
        '}'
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
        let content = arena.alloc(NodeData::CustomNode(Box::new(UpperCaseNode)));

        let start = opening_run.get_opener();
        let end = closing_run.get_closer();

        let mut tmp = start.get_next();
        while let Some(node) = tmp.filter(|node| !std::ptr::eq(*node, end)) {
            let next = node.get_next();
            content.append_child(node);
            tmp = next;
        }

        start.insert_after(content);

        1
    }
}

struct UpperCaseNode;

impl CustomNode for UpperCaseNode {}

fn render_upper_case_node<'a>(renderer: &HtmlRenderer, node: &'a Node<'a>, html: &mut String) {
    for child in get_children(node) {
        if let Some(text) = child.as_text() {
            html.push_str(&text.get_literal().to_uppercase());
        } else {
            renderer.render_node(child, html);
        }
    }
}

struct OneDelimiterProcessor;

impl DelimiterProcessor for OneDelimiterProcessor {
    fn get_opening_character(&self) -> char {
        '+'
    }

    fn get_closing_character(&self) -> char {
        '+'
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
        opening_run.get_opener().insert_after(arena.alloc(Text::new("(1)")));
        closing_run.get_closer().insert_before(arena.alloc(Text::new("(/1)")));
        1
    }
}

struct TwoDelimiterProcessor;

impl DelimiterProcessor for TwoDelimiterProcessor {
    fn get_opening_character(&self) -> char {
        '+'
    }

    fn get_closing_character(&self) -> char {
        '+'
    }

    fn get_min_length(&self) -> usize {
        2
    }

    fn process<'a>(
        &self,
        arena: &'a Arena<'a>,
        opening_run: &dyn DelimiterRun<'a>,
        closing_run: &dyn DelimiterRun<'a>,
    ) -> usize {
        opening_run.get_opener().insert_after(arena.alloc(Text::new("(2)")));
        closing_run.get_closer().insert_before(arena.alloc(Text::new("(/2)")));
        2
    }
}
