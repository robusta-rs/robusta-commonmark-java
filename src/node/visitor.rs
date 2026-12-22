use super::{
    BlockQuote, BulletList, Code, CustomBlock, CustomNode, Document, Emphasis, FencedCodeBlock,
    HardLineBreak, Heading, HtmlBlock, HtmlInline, Image, IndentedCodeBlock, Link,
    LinkReferenceDefinition, ListItem, Node, OrderedList, Paragraph, SoftLineBreak, StrongEmphasis,
    Text, ThematicBreak,
};

/// Node visitor.
///
/// Implementations should implement [`AbstractVisitor`](super::AbstractVisitor) instead of this directly.
pub trait Visitor<'a> {
    fn visit_block_quote(&mut self, node: &'a Node<'a>, block_quote: &'a BlockQuote);

    fn visit_bullet_list(&mut self, node: &'a Node<'a>, bullet_list: &'a BulletList<'a>);

    fn visit_code(&mut self, node: &'a Node<'a>, code: &'a Code<'a>);

    fn visit_document(&mut self, node: &'a Node<'a>, document: &'a Document);

    fn visit_emphasis(&mut self, node: &'a Node<'a>, emphasis: &'a Emphasis<'a>);

    fn visit_fenced_code_block(
        &mut self,
        node: &'a Node<'a>,
        fenced_code_block: &'a FencedCodeBlock<'a>,
    );

    fn visit_hard_line_break(&mut self, node: &'a Node<'a>, hard_line_break: &'a HardLineBreak);

    fn visit_heading(&mut self, node: &'a Node<'a>, heading: &'a Heading);

    fn visit_thematic_break(&mut self, node: &'a Node<'a>, thematic_break: &'a ThematicBreak<'a>);

    fn visit_html_inline(&mut self, node: &'a Node<'a>, html_inline: &'a HtmlInline<'a>);

    fn visit_html_block(&mut self, node: &'a Node<'a>, html_block: &'a HtmlBlock<'a>);

    fn visit_image(&mut self, node: &'a Node<'a>, image: &'a Image<'a>);

    fn visit_indented_code_block(
        &mut self,
        node: &'a Node<'a>,
        indented_code_block: &'a IndentedCodeBlock<'a>,
    );

    fn visit_link(&mut self, node: &'a Node<'a>, link: &'a Link<'a>);

    fn visit_list_item(&mut self, node: &'a Node<'a>, list_item: &'a ListItem);

    fn visit_ordered_list(&mut self, node: &'a Node<'a>, ordered_list: &'a OrderedList<'a>);

    fn visit_paragraph(&mut self, node: &'a Node<'a>, paragraph: &'a Paragraph);

    fn visit_soft_line_break(&mut self, node: &'a Node<'a>, soft_line_break: &'a SoftLineBreak);

    fn visit_strong_emphasis(
        &mut self,
        node: &'a Node<'a>,
        strong_emphasis: &'a StrongEmphasis<'a>,
    );

    fn visit_text(&mut self, node: &'a Node<'a>, text: &'a Text<'a>);

    fn visit_link_reference_definition(
        &mut self,
        node: &'a Node<'a>,
        link_reference_definition: &'a LinkReferenceDefinition<'a>,
    );

    fn visit_custom_block(&mut self, node: &'a Node<'a>, custom_block: &'a dyn CustomBlock);

    fn visit_custom_node(&mut self, node: &'a Node<'a>, custom_node: &'a dyn CustomNode);
}
