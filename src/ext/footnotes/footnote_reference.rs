use crate::node::CustomNode;

/// A footnote reference, e.g. `[^foo]` in `Some text with a footnote[^foo]`
///
/// The [label](Self::get_label) is the text within brackets after `^`, so `foo` in the example. It needs to match the
/// label of a corresponding [`FootnoteDefinition`](super::FootnoteDefinition) for the footnote to be parsed.
pub struct FootnoteReference {
    label: String,
}

impl CustomNode for FootnoteReference {}

impl FootnoteReference {
    pub fn new(label: String) -> Self {
        Self { label }
    }

    pub fn get_label(&self) -> &str {
        &self.label
    }
}
