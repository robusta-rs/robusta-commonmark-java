use super::{
    BlockQuote, BulletList, Code, CustomBlock, CustomNode, Document, Emphasis, FencedCodeBlock,
    HardLineBreak, Heading, HtmlBlock, HtmlInline, Image, IndentedCodeBlock, Link,
    LinkReferenceDefinition, ListItem, Node, OrderedList, Paragraph, SoftLineBreak, StrongEmphasis,
    Text, ThematicBreak, Visitor,
};

/// Abstract visitor that visits all children by default.
///
/// Can be used to only process certain nodes. If you override a method and want visiting to descend into children, call
/// [`Self::visit_children`].
pub trait AbstractVisitor<'a> {
    fn visit_block_quote(&mut self, node: &'a Node<'a>, _block_quote: &'a BlockQuote) {
        self.visit_children(node);
    }

    fn visit_bullet_list(&mut self, node: &'a Node<'a>, _bullet_list: &'a BulletList<'a>) {
        self.visit_children(node);
    }

    fn visit_code(&mut self, node: &'a Node<'a>, _code: &'a Code<'a>) {
        self.visit_children(node);
    }

    fn visit_document(&mut self, node: &'a Node<'a>, _document: &'a Document) {
        self.visit_children(node);
    }

    fn visit_emphasis(&mut self, node: &'a Node<'a>, _emphasis: &'a Emphasis<'a>) {
        self.visit_children(node);
    }

    fn visit_fenced_code_block(
        &mut self,
        node: &'a Node<'a>,
        _fenced_code_block: &'a FencedCodeBlock<'a>,
    ) {
        self.visit_children(node);
    }

    fn visit_hard_line_break(&mut self, node: &'a Node<'a>, _hard_line_break: &'a HardLineBreak) {
        self.visit_children(node);
    }

    fn visit_heading(&mut self, node: &'a Node<'a>, _heading: &'a Heading) {
        self.visit_children(node);
    }

    fn visit_thematic_break(&mut self, node: &'a Node<'a>, _thematic_break: &'a ThematicBreak<'a>) {
        self.visit_children(node);
    }

    fn visit_html_inline(&mut self, node: &'a Node<'a>, _html_inline: &'a HtmlInline<'a>) {
        self.visit_children(node);
    }

    fn visit_html_block(&mut self, node: &'a Node<'a>, _html_block: &'a HtmlBlock<'a>) {
        self.visit_children(node);
    }

    fn visit_image(&mut self, node: &'a Node<'a>, _image: &'a Image<'a>) {
        self.visit_children(node);
    }

    fn visit_indented_code_block(
        &mut self,
        node: &'a Node<'a>,
        _indented_code_block: &'a IndentedCodeBlock<'a>,
    ) {
        self.visit_children(node);
    }

    fn visit_link(&mut self, node: &'a Node<'a>, _link: &'a Link<'a>) {
        self.visit_children(node);
    }

    fn visit_list_item(&mut self, node: &'a Node<'a>, _list_item: &'a ListItem) {
        self.visit_children(node);
    }

    fn visit_ordered_list(&mut self, node: &'a Node<'a>, _ordered_list: &'a OrderedList<'a>) {
        self.visit_children(node);
    }

    fn visit_paragraph(&mut self, node: &'a Node<'a>, _paragraph: &'a Paragraph) {
        self.visit_children(node);
    }

    fn visit_soft_line_break(&mut self, node: &'a Node<'a>, _soft_line_break: &'a SoftLineBreak) {
        self.visit_children(node);
    }

    fn visit_strong_emphasis(
        &mut self,
        node: &'a Node<'a>,
        _strong_emphasis: &'a StrongEmphasis<'a>,
    ) {
        self.visit_children(node);
    }

    fn visit_text(&mut self, node: &'a Node<'a>, _text: &'a Text<'a>) {
        self.visit_children(node);
    }

    fn visit_link_reference_definition(
        &mut self,
        node: &'a Node<'a>,
        _link_reference_definition: &'a LinkReferenceDefinition<'a>,
    ) {
        self.visit_children(node);
    }

    fn visit_custom_block(&mut self, node: &'a Node<'a>, _custom_block: &'a dyn CustomBlock) {
        self.visit_children(node);
    }

    fn visit_custom_node(&mut self, node: &'a Node<'a>, _custom_node: &'a dyn CustomNode) {
        self.visit_children(node);
    }

    /// Visit the child nodes.
    fn visit_children(&mut self, parent: &'a Node<'a>) {
        let mut node = parent.get_first_child();
        while let Some(current) = node {
            // A subclass of this visitor might modify the node, resulting in getNext returning a different node or no
            // node after visiting it. So get the next node before visiting.
            let next = current.get_next();
            current.accept(self);
            node = next;
        }
    }
}

impl<'a, V: AbstractVisitor<'a> + ?Sized> Visitor<'a> for V {
    fn visit_block_quote(&mut self, node: &'a Node<'a>, block_quote: &'a BlockQuote) {
        AbstractVisitor::visit_block_quote(self, node, block_quote);
    }

    fn visit_bullet_list(&mut self, node: &'a Node<'a>, bullet_list: &'a BulletList<'a>) {
        AbstractVisitor::visit_bullet_list(self, node, bullet_list);
    }

    fn visit_code(&mut self, node: &'a Node<'a>, code: &'a Code<'a>) {
        AbstractVisitor::visit_code(self, node, code);
    }

    fn visit_document(&mut self, node: &'a Node<'a>, document: &'a Document) {
        AbstractVisitor::visit_document(self, node, document);
    }

    fn visit_emphasis(&mut self, node: &'a Node<'a>, emphasis: &'a Emphasis<'a>) {
        AbstractVisitor::visit_emphasis(self, node, emphasis);
    }

    fn visit_fenced_code_block(
        &mut self,
        node: &'a Node<'a>,
        fenced_code_block: &'a FencedCodeBlock<'a>,
    ) {
        AbstractVisitor::visit_fenced_code_block(self, node, fenced_code_block);
    }

    fn visit_hard_line_break(&mut self, node: &'a Node<'a>, hard_line_break: &'a HardLineBreak) {
        AbstractVisitor::visit_hard_line_break(self, node, hard_line_break);
    }

    fn visit_heading(&mut self, node: &'a Node<'a>, heading: &'a Heading) {
        AbstractVisitor::visit_heading(self, node, heading);
    }

    fn visit_thematic_break(&mut self, node: &'a Node<'a>, thematic_break: &'a ThematicBreak<'a>) {
        AbstractVisitor::visit_thematic_break(self, node, thematic_break);
    }

    fn visit_html_inline(&mut self, node: &'a Node<'a>, html_inline: &'a HtmlInline<'a>) {
        AbstractVisitor::visit_html_inline(self, node, html_inline);
    }

    fn visit_html_block(&mut self, node: &'a Node<'a>, html_block: &'a HtmlBlock<'a>) {
        AbstractVisitor::visit_html_block(self, node, html_block);
    }

    fn visit_image(&mut self, node: &'a Node<'a>, image: &'a Image<'a>) {
        AbstractVisitor::visit_image(self, node, image);
    }

    fn visit_indented_code_block(
        &mut self,
        node: &'a Node<'a>,
        indented_code_block: &'a IndentedCodeBlock<'a>,
    ) {
        AbstractVisitor::visit_indented_code_block(self, node, indented_code_block);
    }

    fn visit_link(&mut self, node: &'a Node<'a>, link: &'a Link<'a>) {
        AbstractVisitor::visit_link(self, node, link);
    }

    fn visit_list_item(&mut self, node: &'a Node<'a>, list_item: &'a ListItem) {
        AbstractVisitor::visit_list_item(self, node, list_item);
    }

    fn visit_ordered_list(&mut self, node: &'a Node<'a>, ordered_list: &'a OrderedList<'a>) {
        AbstractVisitor::visit_ordered_list(self, node, ordered_list);
    }

    fn visit_paragraph(&mut self, node: &'a Node<'a>, paragraph: &'a Paragraph) {
        AbstractVisitor::visit_paragraph(self, node, paragraph);
    }

    fn visit_soft_line_break(&mut self, node: &'a Node<'a>, soft_line_break: &'a SoftLineBreak) {
        AbstractVisitor::visit_soft_line_break(self, node, soft_line_break);
    }

    fn visit_strong_emphasis(
        &mut self,
        node: &'a Node<'a>,
        strong_emphasis: &'a StrongEmphasis<'a>,
    ) {
        AbstractVisitor::visit_strong_emphasis(self, node, strong_emphasis);
    }

    fn visit_text(&mut self, node: &'a Node<'a>, text: &'a Text<'a>) {
        AbstractVisitor::visit_text(self, node, text);
    }

    fn visit_link_reference_definition(
        &mut self,
        node: &'a Node<'a>,
        link_reference_definition: &'a LinkReferenceDefinition<'a>,
    ) {
        AbstractVisitor::visit_link_reference_definition(self, node, link_reference_definition);
    }

    fn visit_custom_block(&mut self, node: &'a Node<'a>, custom_block: &'a dyn CustomBlock) {
        AbstractVisitor::visit_custom_block(self, node, custom_block);
    }

    fn visit_custom_node(&mut self, node: &'a Node<'a>, custom_node: &'a dyn CustomNode) {
        AbstractVisitor::visit_custom_node(self, node, custom_node);
    }
}
