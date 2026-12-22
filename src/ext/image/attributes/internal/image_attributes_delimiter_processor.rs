use std::sync::LazyLock;

use indexmap::IndexMap;
use regex::Regex;

use crate::{
    Arena,
    ext::image::attributes::ImageAttributes,
    node::{NodeData, Nodes},
    parser::delimiter::{DelimiterProcessor, DelimiterRun},
};

// Only allow a defined set of attributes to be used.
const SUPPORTED_ATTRIBUTES: [&str; 2] = ["width", "height"];

// `\s` as Java matches it
static WHITESPACE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[ \t\n\x0B\x0C\r]+").expect("valid pattern"));

pub struct ImageAttributesDelimiterProcessor;

impl DelimiterProcessor for ImageAttributesDelimiterProcessor {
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
        if opening_run.length() != 1 {
            return 0;
        }

        // Check if the attributes can be applied - if the previous node is an Image, and if all the attributes are in
        // the set of SUPPORTED_ATTRIBUTES
        let opener = opening_run.get_opener();
        let Some(node_to_style) = opener.get_previous().filter(|node| node.as_image().is_some())
        else {
            return 0;
        };

        let mut to_unlink = Vec::new();
        let mut content = String::new();

        for node in Nodes::between(opener, closing_run.get_closer()) {
            // Only Text nodes can be used for attributes
            if let Some(text) = node.as_text() {
                content.push_str(text.get_literal());
                to_unlink.push(node);
            } else {
                // This node type is not supported, so stop here (no need to check any further ones).
                return 0;
            }
        }

        let mut attributes_map = IndexMap::default();
        for s in without_trailing_empty(WHITESPACE.split(&content)) {
            let attribute = without_trailing_empty(s.split('='));
            if attribute.len() > 1
                && SUPPORTED_ATTRIBUTES.contains(&attribute[0].to_lowercase().as_str())
            {
                attributes_map.insert(attribute[0].to_string(), attribute[1].to_string());
            } else {
                // This attribute is not supported, so stop here (no need to check any further ones).
                return 0;
            }
        }

        // Unlink the tmp nodes
        for node in to_unlink {
            node.unlink();
        }

        if !attributes_map.is_empty() {
            let image_attributes = ImageAttributes::new(attributes_map);

            // The new node is added as a child of the image node to which the attributes apply.
            node_to_style
                .append_child(arena.alloc(NodeData::CustomNode(Box::new(image_attributes))));
        }

        1
    }
}

/// The parts that Java's `String.split` returns: without the empty ones at the end, unless the separator is not in the
/// string.
fn without_trailing_empty<'s, I: Iterator<Item = &'s str>>(parts: I) -> Vec<&'s str> {
    let mut parts: Vec<_> = parts.collect();
    if parts.len() > 1 {
        let len = parts.iter().rposition(|part| !part.is_empty()).map_or(0, |last| last + 1);
        parts.truncate(len);
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::without_trailing_empty;

    #[test]
    fn splits_as_java() {
        let split = |s: &'static str| without_trailing_empty(s.split('='));
        assert_eq!(split("height=5"), ["height", "5"]);
        assert_eq!(split("height=="), ["height"]);
        assert_eq!(split("height==5"), ["height", "", "5"]);
        assert_eq!(split("=5"), ["", "5"]);
        assert_eq!(split("="), [""; 0]);
        assert_eq!(split(""), [""]);
    }
}
