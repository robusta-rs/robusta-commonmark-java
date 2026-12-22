use std::collections::HashMap;

use robusta_commonmark_java::node::{AbstractVisitor, Node};

use super::nodes::get_children;

/// Markers by line and column.
type Markers = HashMap<(usize, usize), Vec<char>>;

/// Render source spans in the document using source position's line and column index.
pub fn render<'a>(document: &'a Node<'a>, source: &str) -> String {
    let mut visitor = SourceSpanMarkersVisitor::default();
    document.accept(&mut visitor);

    let mut sb = String::new();
    for (line_index, line) in source.lines().enumerate() {
        for (i, c) in line.char_indices() {
            append_markers(&visitor.markers, (line_index, i), &mut sb);
            sb.push(c);
        }
        append_markers(&visitor.markers, (line_index, line.len()), &mut sb);
        sb.push('\n');
    }
    sb
}

fn append_markers(markers: &Markers, position: (usize, usize), sb: &mut String) {
    sb.extend(markers.get(&position).into_iter().flatten());
}

#[derive(Default)]
struct SourceSpanMarkersVisitor {
    markers: Markers,
    marker_index: usize,
}

impl<'a> AbstractVisitor<'a> for SourceSpanMarkersVisitor {
    fn visit_children(&mut self, parent: &'a Node<'a>) {
        const OPENING: [char; 6] = ['(', '{', '[', '<', '⸢', '⸤'];
        const CLOSING: [char; 6] = [')', '}', ']', '>', '⸣', '⸥'];

        if !parent.get_source_spans().is_empty() {
            for source_span in parent.get_source_spans().iter() {
                let line = source_span.get_line_index();
                let start = source_span.get_column_index();
                let end = start.checked_add_signed(source_span.get_length()).unwrap();
                let opener = OPENING[self.marker_index % OPENING.len()];
                let closer = CLOSING[self.marker_index % CLOSING.len()];
                self.markers.entry((line, start)).or_default().push(opener);
                self.markers.entry((line, end)).or_default().insert(0, closer);
            }
            self.marker_index += 1;
        }
        for child in get_children(parent) {
            child.accept(self);
        }
    }
}
