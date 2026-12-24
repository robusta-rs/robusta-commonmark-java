use robusta_commonmark_java::{
    Arena,
    ext::gfm::{
        alerts::AlertsExtension, strikethrough::StrikethroughExtension, tables::TablesExtension,
    },
    parser::{Builder, IncludeSourceSpans, Parser},
};

use crate::common::{example_reader::read_examples, read_fixture, tree_dump::dump};

/// Compares the trees of the examples whose info contains `info`.
#[track_caller]
fn assert_trees(name: &str, info: &str, parser_builder: Builder) {
    let parser = parser_builder.include_source_spans(IncludeSourceSpans::BlocksAndInlines).build();
    let suffix = if info.is_empty() { String::new() } else { format!(".{info}") };
    let expected = read_fixture(&format!("{name}{suffix}.tree.txt"));
    let mut expected = expected.split_inclusive('\n').peekable();
    let examples = read_examples(&read_fixture(&format!("{name}.txt")));
    for (i, example) in examples.iter().filter(|example| example.info.contains(info)).enumerate() {
        assert_eq!(expected.next(), Some(format!("example {}\n", i + 1).as_str()));
        let mut expected_tree = String::new();
        while let Some(line) = expected.next_if(|line| line.starts_with(' ')) {
            expected_tree.push_str(line);
        }

        let arena = Arena::new();
        let mut tree = String::new();
        dump(parser.parse(&arena, &example.source), 1, &mut tree);
        assert_eq!(tree, expected_tree, "example {} of {name}: {:?}", i + 1, example.source);
    }
    assert_eq!(expected.next(), None);
}

#[test]
fn spec() {
    assert_trees("spec", "", Parser::builder());
}

#[test]
fn regressions() {
    assert_trees("cmark-regression", "", Parser::builder());
    assert_trees("commonmark.js-regression", "", Parser::builder());
}

#[test]
fn gfm_spec_tables() {
    let parser_builder = Parser::builder().extensions([&TablesExtension::create() as _]);
    assert_trees("gfm-spec", "table", parser_builder);
}

#[test]
fn gfm_spec_strikethrough() {
    let parser_builder = Parser::builder().extensions([&StrikethroughExtension::create() as _]);
    assert_trees("gfm-spec", "strikethrough", parser_builder);
}

#[test]
fn alerts_spec() {
    let parser_builder = Parser::builder().extensions([&AlertsExtension::create() as _]);
    assert_trees("alerts-spec", "alert", parser_builder);
}
