use super::{Node, NodeData};

/// Block nodes such as paragraphs, list blocks, code blocks etc.
impl<'a> Node<'a> {
    /// Whether this is a block node, as opposed to an inline node.
    pub fn is_block(&self) -> bool {
        matches!(
            self.data(),
            NodeData::BlockQuote(_)
                | NodeData::BulletList(_)
                | NodeData::CustomBlock(_)
                | NodeData::Document(_)
                | NodeData::FencedCodeBlock(_)
                | NodeData::Heading(_)
                | NodeData::HtmlBlock(_)
                | NodeData::IndentedCodeBlock(_)
                | NodeData::LinkReferenceDefinition(_)
                | NodeData::ListItem(_)
                | NodeData::OrderedList(_)
                | NodeData::Paragraph(_)
                | NodeData::ThematicBreak(_)
        )
    }

    pub(super) fn check_block_parent(parent: &Node<'a>) {
        assert!(parent.is_block(), "Parent of block must also be block (can not be inline)");
    }
}
