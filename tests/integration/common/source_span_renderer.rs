use std::{collections::HashMap, hash::Hash};

use robusta_commonmark_java::node::{AbstractVisitor, Node};

use super::nodes::get_children;

/// Render source spans in the document using source position's line and column index.
pub fn render_with_line_column<'a>(document: &'a Node<'a>, source: &str) -> String {
    let mut visitor = SourceSpanMarkersVisitor::default();
    document.accept(&mut visitor);

    let mut sb = String::new();
    for (line_index, line) in source.lines().enumerate() {
        for (i, c) in line.char_indices() {
            append_markers(&visitor.line_column_markers, &(line_index, i), &mut sb);
            sb.push(c);
        }
        append_markers(&visitor.line_column_markers, &(line_index, line.len()), &mut sb);
        sb.push('\n');
    }
    sb
}

/// Render source spans in the document using source position's input index.
pub fn render_with_input_index<'a>(document: &'a Node<'a>, source: &str) -> String {
    let mut visitor = SourceSpanMarkersVisitor::default();
    document.accept(&mut visitor);

    let mut sb = String::new();
    for (i, c) in source.char_indices() {
        append_markers(&visitor.input_index_markers, &i, &mut sb);
        sb.push(c);
    }
    sb
}

fn append_markers<K: Eq + Hash>(markers: &HashMap<K, Vec<char>>, position: &K, sb: &mut String) {
    sb.extend(markers.get(position).into_iter().flatten());
}

#[derive(Default)]
struct SourceSpanMarkersVisitor {
    line_column_markers: HashMap<(usize, usize), Vec<char>>,
    input_index_markers: HashMap<usize, Vec<char>>,
    marker_index: usize,
}

impl<'a> AbstractVisitor<'a> for SourceSpanMarkersVisitor {
    fn visit_children(&mut self, parent: &'a Node<'a>) {
        const OPENING: [char; 6] = ['(', '{', '[', '<', '⸢', '⸤'];
        const CLOSING: [char; 6] = [')', '}', ']', '>', '⸣', '⸥'];

        if !parent.get_source_spans().is_empty() {
            for source_span in parent.get_source_spans().iter() {
                let line = source_span.get_line_index();
                let col = source_span.get_column_index();
                let input = source_span.get_input_index();
                let length = source_span.get_length();
                let opener = OPENING[self.marker_index % OPENING.len()];
                let closer = CLOSING[self.marker_index % CLOSING.len()];
                self.line_column_markers.entry((line, col)).or_default().push(opener);
                self.line_column_markers.entry((line, col + length)).or_default().insert(0, closer);

                self.input_index_markers.entry(input).or_default().push(opener);
                self.input_index_markers.entry(input + length).or_default().insert(0, closer);
            }
            self.marker_index += 1;
        }
        for child in get_children(parent) {
            child.accept(self);
        }
    }
}
