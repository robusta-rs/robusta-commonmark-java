use robusta_commonmark_java::{
    Arena,
    ext::front::matter::{
        YamlFrontMatterExtension, YamlFrontMatterRawContent, YamlFrontMatterVisitor,
        parser::RawContentParserFactory,
    },
    node::Node,
};

use crate::common::{
    nodes::as_custom,
    yaml_front_matter_test_case::{
        self, assert_front_matter_data, assert_rendering, get_front_matter_content,
    },
};

#[test]
fn front_matter_as_raw_content() {
    let input = "---\n  first: foo\n  second: bar\n...\n\ngreat";

    assert_eq!(get_front_matter_content(&extension(), input), "  first: foo\n  second: bar\n");
    assert_rendering(&extension(), input, "<p>great</p>\n");
}

#[test]
fn indented_dashes_do_not_terminate_front_matter() {
    let input = "---\n  first: foo\n  second: |\n    ---\n  third: bar\n...\n\ngreat";

    assert_eq!(
        get_front_matter_content(&extension(), input),
        "  first: foo\n  second: |\n    ---\n  third: bar\n"
    );
    assert_rendering(&extension(), input, "<p>great</p>\n");
}

#[test]
fn content_node_can_be_modified() {
    let arena = Arena::new();
    let document = parse(&arena, "---\nhello: world\n---\n");
    let content_node = document.get_first_child().unwrap().get_first_child().unwrap();
    let content_node = as_custom::<YamlFrontMatterRawContent>(content_node).unwrap();

    content_node.set_content("see: you\n".to_string());

    let mut visitor = YamlFrontMatterVisitor::new();
    document.accept(&mut visitor);

    assert!(visitor.is_front_matter_present());
    assert_eq!(visitor.get_raw_content(), "see: you\n");
}

#[test]
fn data_nodes_not_present() {
    assert_front_matter_data(&extension(), "---\nhello: world\n...\n\ngreat", &[]);
}

#[test]
fn front_matter_present() {
    let arena = Arena::new();
    let document = parse(&arena, "---\nhello: world\n...\n\ngreat");
    let mut visitor = YamlFrontMatterVisitor::new();
    document.accept(&mut visitor);

    assert_ne!(visitor.get_raw_content(), "");
    assert!(visitor.is_front_matter_present());
}

#[test]
fn front_matter_not_present() {
    let arena = Arena::new();
    let document = parse(&arena, "great!");
    let mut visitor = YamlFrontMatterVisitor::new();
    document.accept(&mut visitor);

    assert_eq!(visitor.get_raw_content(), "");
    assert!(!visitor.is_front_matter_present());
}

fn extension() -> YamlFrontMatterExtension {
    YamlFrontMatterExtension::create_with_parser(RawContentParserFactory)
}

fn parse<'a>(arena: &'a Arena<'a>, input: &'a str) -> &'a Node<'a> {
    yaml_front_matter_test_case::parse(&extension(), arena, input)
}
