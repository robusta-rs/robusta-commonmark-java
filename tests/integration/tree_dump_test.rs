use robusta_commonmark_java::{
    Arena,
    parser::{IncludeSourceSpans, Parser},
};

use crate::common::{example_reader::read_examples, read_fixture, tree_dump::dump};

#[track_caller]
fn assert_trees(name: &str) {
    let parser =
        Parser::builder().include_source_spans(IncludeSourceSpans::BlocksAndInlines).build();
    let expected = read_fixture(&format!("{name}.tree.txt"));
    let mut expected = expected.split_inclusive('\n').peekable();
    for (i, example) in read_examples(&read_fixture(&format!("{name}.txt"))).iter().enumerate() {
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
    assert_trees("spec");
}

#[test]
fn regressions() {
    assert_trees("cmark-regression");
    assert_trees("commonmark.js-regression");
}
