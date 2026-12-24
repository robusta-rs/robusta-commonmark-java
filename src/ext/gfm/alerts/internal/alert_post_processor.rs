use std::sync::LazyLock;

use regex::Regex;
use rustc_hash::FxHashSet;

use crate::{
    Arena,
    ext::gfm::alerts::Alert,
    node::{Node, NodeData},
    parser::PostProcessor,
};

// Alert type marker, matching any case (GitHub supports lowercase, mixed, and uppercase)
// `\s` as Java matches it, which is ASCII
static ALERT_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\[!([a-zA-Z]+)\][ \t\n\x0B\x0C\r]*$").expect("valid pattern"));

pub struct AlertPostProcessor {
    allowed_types: FxHashSet<String>,
}

impl AlertPostProcessor {
    pub fn new(allowed_types: FxHashSet<String>) -> Self {
        Self { allowed_types }
    }

    fn try_convert_to_alert<'a>(&self, arena: &'a Arena<'a>, block_quote: &'a Node<'a>) {
        let Some(paragraph) =
            block_quote.get_first_child().filter(|node| node.as_paragraph().is_some())
        else {
            return;
        };

        let Some(first_inline) = paragraph.get_first_child() else {
            return;
        };
        let Some(text_node) = first_inline.as_text() else {
            return;
        };

        // The alert marker can be the entire text node content, or just the first line before a line break (trailing
        // spaces create a `HardLineBreak` instead of `SoftLineBreak`).
        let after_marker = first_inline.get_next();
        if after_marker.is_some_and(|node| {
            node.as_soft_line_break().is_none() && node.as_hard_line_break().is_none()
        }) {
            // Text followed by something other than a line break - not an alert
            return;
        }

        let Some(captures) = ALERT_PATTERN.captures(text_node.get_literal()) else {
            return;
        };

        let r#type = captures[1].to_ascii_uppercase();
        if !self.allowed_types.contains(&r#type) {
            return;
        }

        // Must have content after the marker line. An alert with ONLY the marker and no content is a normal blockquote
        // on GitHub.
        if let Some(after_marker) = after_marker {
            // There's a line break after marker - check if there's content after it
            if after_marker.get_next().is_none() && paragraph.get_next().is_none() {
                return;
            }
            after_marker.unlink();
        } else {
            // Marker is the only thing in the paragraph
            if paragraph.get_next().is_none() {
                return;
            }
        }

        // Valid alert. Create Alert node and transfer children.
        let alert = arena.alloc(NodeData::CustomBlock(Box::new(Alert::new(r#type))));
        alert.set_source_spans(block_quote.get_source_spans().to_vec());
        block_quote.insert_after(alert);

        // Remove the marker text from the first paragraph
        first_inline.unlink();

        // If paragraph is now empty, remove it
        if paragraph.get_first_child().is_none() {
            paragraph.unlink();
        }

        // Move remaining children from blockquote to alert
        let mut child = block_quote.get_first_child();
        while let Some(node) = child {
            child = node.get_next();
            alert.append_child(node);
        }

        block_quote.unlink();
    }
}

impl PostProcessor for AlertPostProcessor {
    fn process<'a>(&self, arena: &'a Arena<'a>, document: &'a Node<'a>) -> &'a Node<'a> {
        // Only look at direct children of Document — GitHub only detects alerts at the top level.
        let mut child = document.get_first_child();
        while let Some(node) = child {
            child = node.get_next();
            if node.as_block_quote().is_some() {
                self.try_convert_to_alert(arena, node);
            }
        }
        document
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pattern_matches_as_in_java() {
        assert!(ALERT_PATTERN.is_match("[!NOTE] \t\n\u{B}\u{C}\r"));
        for not_whitespace in ['\u{85}', '\u{A0}', '\u{2028}'] {
            assert!(!ALERT_PATTERN.is_match(&format!("[!NOTE]{not_whitespace}")));
        }
    }
}
