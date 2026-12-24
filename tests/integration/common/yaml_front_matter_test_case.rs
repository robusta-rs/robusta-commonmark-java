use robusta_commonmark_java::{
    Arena,
    ext::front::matter::{YamlFrontMatterExtension, YamlFrontMatterVisitor},
    node::Node,
    parser::Parser,
};

use super::html_renderer::HtmlRenderer;

pub fn parse<'a>(
    extension: &YamlFrontMatterExtension,
    arena: &'a Arena<'a>,
    input: &'a str,
) -> &'a Node<'a> {
    Parser::builder().extensions([extension as _]).build().parse(arena, input)
}

#[track_caller]
pub fn assert_rendering(extension: &YamlFrontMatterExtension, source: &str, expected: &str) {
    let arena = Arena::new();
    let html = HtmlRenderer::default().render(parse(extension, &arena, source));
    assert_eq!(html, expected, "{source:?}");
}

pub fn get_front_matter_content(extension: &YamlFrontMatterExtension, input: &str) -> String {
    let arena = Arena::new();
    YamlFrontMatterVisitor::read_raw_content(parse(extension, &arena, input))
}

#[track_caller]
pub fn assert_front_matter_data(
    extension: &YamlFrontMatterExtension,
    input: &str,
    expected: &[(&str, &[&str])],
) {
    let arena = Arena::new();
    let data = YamlFrontMatterVisitor::read_data(parse(extension, &arena, input));
    assert!(data.keys().eq(expected.iter().map(|(key, _)| key)), "{data:?}");
    for (key, values) in expected {
        assert_eq!(data[*key], *values, "{key}");
    }
}
