//! Tests various substrings of the spec examples to check for out of bounds panics.

use robusta_commonmark_java::{Arena, parser::Parser};

use crate::common::{example_reader::read_examples, read_fixture};

#[test]
fn substrings() {
    let parser = Parser::builder().build();
    for example in read_examples(&read_fixture("spec.txt")) {
        let input = example.source;
        for (i, _) in input.char_indices().skip(1) {
            // Check possibly truncated block/inline starts
            parser.parse(&Arena::new(), &input[i..]);
            // Check possibly truncated block/inline ends
            parser.parse(&Arena::new(), &input[..i]);
        }
    }
}
