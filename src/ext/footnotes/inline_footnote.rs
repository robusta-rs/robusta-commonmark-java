use crate::node::CustomNode;

/// An inline footnote, e.g. `^[foo]`, with the text within brackets as children.
pub struct InlineFootnote;

impl CustomNode for InlineFootnote {}
