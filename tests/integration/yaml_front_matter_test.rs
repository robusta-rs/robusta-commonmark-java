use robusta_commonmark_java::{
    Arena,
    ext::front::matter::{YamlFrontMatterExtension, YamlFrontMatterNode, YamlFrontMatterVisitor},
    node::{CustomNode, Node, NodeData},
    parser::Parser,
};

use crate::common::{html_renderer::HtmlRenderer, nodes::as_custom};

#[test]
fn simple_value() {
    let input = "---\nhello: world\n...\n\ngreat";

    assert_front_matter(input, &[("hello", &["world"])]);
    assert_rendering(input, "<p>great</p>\n");
}

#[test]
fn empty_value() {
    let input = "---\nkey:\n---\n\ngreat";

    assert_front_matter(input, &[("key", &[])]);
    assert_rendering(input, "<p>great</p>\n");
}

#[test]
fn list_values() {
    let input = "---\nlist:\n  - value1\n  - value2\n...\n\ngreat";

    assert_front_matter(input, &[("list", &["value1", "value2"])]);
    assert_rendering(input, "<p>great</p>\n");
}

#[test]
fn literal_value_1() {
    let input = "---\nliteral: |\n  hello markdown!\n  literal thing...\n---\n\ngreat";

    assert_front_matter(input, &[("literal", &["hello markdown!\nliteral thing..."])]);
    assert_rendering(input, "<p>great</p>\n");
}

#[test]
fn literal_value_2() {
    let input = "---\nliteral: |\n  - hello markdown!\n---\n\ngreat";

    assert_front_matter(input, &[("literal", &["- hello markdown!"])]);
    assert_rendering(input, "<p>great</p>\n");
}

#[test]
fn complex_values() {
    let input = "---\nsimple: value\nliteral: |\n  hello markdown!\n\n  literal literal\nlist:\n    - value1\n    - value2\n---\ngreat";

    assert_front_matter(
        input,
        &[
            ("simple", &["value"]),
            ("literal", &["hello markdown!\n\nliteral literal"]),
            ("list", &["value1", "value2"]),
        ],
    );
    assert_rendering(input, "<p>great</p>\n");
}

#[test]
fn empty() {
    let input = "---\n---\ntest";

    assert_front_matter(input, &[]);
    assert_rendering(input, "<p>test</p>\n");
}

#[test]
fn yaml_in_paragraph() {
    let input = "# hello\n\nhello markdown world!\n---\nhello: world\n---";

    assert_front_matter(input, &[]);
    assert_rendering(
        input,
        "<h1>hello</h1>\n<h2>hello markdown world!</h2>\n<h2>hello: world</h2>\n",
    );
}

#[test]
fn yaml_on_second_line() {
    let input = "hello\n\n---\nhello: world\n---";

    assert_front_matter(input, &[]);
    assert_rendering(input, "<p>hello</p>\n<hr />\n<h2>hello: world</h2>\n");
}

#[test]
fn non_matched_start_tag() {
    let input = "----\ntest";

    assert_front_matter(input, &[]);
    assert_rendering(input, "<hr />\n<p>test</p>\n");
}

#[test]
fn in_list() {
    let input = "* ---\n  ---\ntest";

    assert_front_matter(input, &[]);
    assert_rendering(input, "<ul>\n<li>\n<hr />\n<hr />\n</li>\n</ul>\n<p>test</p>\n");
}

#[test]
fn visitor_ignores_other_custom_nodes() {
    let arena = Arena::new();
    let document = parse(&arena, "---\nhello: world\n---\n");
    document.append_child(arena.alloc(NodeData::CustomNode(Box::new(TestNode))));

    assert_data(document, &[("hello", &["world"])]);
}

#[test]
fn nodes_can_be_modified() {
    let arena = Arena::new();
    let document = parse(&arena, "---\nhello: world\n---\n");
    let node = document.get_first_child().unwrap().get_first_child().unwrap();
    let node = as_custom::<YamlFrontMatterNode>(node).unwrap();
    node.set_key("see".to_string());
    node.set_values(vec!["you".to_string()]);

    assert_data(document, &[("see", &["you"])]);
}

#[test]
fn dot_in_keys() {
    assert_front_matter("---\nms.author: author\n---\n", &[("ms.author", &["author"])]);
}

#[test]
fn single_quoted_literals() {
    assert_front_matter(
        "---\nstring: 'It''s me'\nlist:\n  - 'I''m here'\n---\n",
        &[("string", &["It's me"]), ("list", &["I'm here"])],
    );
}

#[test]
fn double_quoted_literal() {
    assert_front_matter(
        "---\nstring: \"backslash: \\\\ quote: \\\"\"\nlist:\n  - \"hey\"\n---\n",
        &[("string", &["backslash: \\ quote: \""]), ("list", &["hey"])],
    );
}

#[test]
fn value_that_is_only_a_quote() {
    assert_front_matter(
        "---\nstring: '\nlist:\n  - '\n---\n",
        &[("string", &["'"]), ("list", &["'"])],
    );
    assert_front_matter(
        "---\nstring: \"\nlist:\n  - \"\n---\n",
        &[("string", &["\""]), ("list", &["\""])],
    );
}

#[track_caller]
fn assert_rendering(source: &str, expected: &str) {
    let arena = Arena::new();
    let html = HtmlRenderer::default().render(parse(&arena, source));
    assert_eq!(html, expected, "{source:?}");
}

#[track_caller]
fn assert_front_matter(input: &str, expected: &[(&str, &[&str])]) {
    let arena = Arena::new();
    assert_data(parse(&arena, input), expected);
}

#[track_caller]
fn assert_data<'a>(document: &'a Node<'a>, expected: &[(&str, &[&str])]) {
    let mut visitor = YamlFrontMatterVisitor::new();
    document.accept(&mut visitor);

    let data = visitor.get_data();
    assert!(data.keys().eq(expected.iter().map(|(key, _)| key)), "{data:?}");
    for (key, values) in expected {
        assert_eq!(data[*key], *values, "{key}");
    }
}

fn parse<'a>(arena: &'a Arena<'a>, input: &'a str) -> &'a Node<'a> {
    Parser::builder()
        .extensions([&YamlFrontMatterExtension::create() as _])
        .build()
        .parse(arena, input)
}

/// Custom node for tests
struct TestNode;

impl CustomNode for TestNode {}
