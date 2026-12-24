use crate::node::CustomBlock;

/// A footnote definition, e.g.:
///
/// ```markdown
/// [^foo]: This is the footnote text
/// ```
///
/// The [label](Self::get_label) is the text in brackets after `^`, so `foo` in the example. The contents of the
/// footnote are child nodes of the definition, a [`Paragraph`](crate::node::Paragraph) in the example.
///
/// Footnote definitions are parsed even if there's no corresponding [`FootnoteReference`](super::FootnoteReference).
pub struct FootnoteDefinition {
    label: String,
}

impl CustomBlock for FootnoteDefinition {}

impl FootnoteDefinition {
    pub fn new(label: String) -> Self {
        Self { label }
    }

    pub fn get_label(&self) -> &str {
        &self.label
    }
}
