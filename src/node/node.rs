use std::{
    cell::{Cell, Ref, RefCell},
    fmt, ptr,
};

use super::{
    BlockQuote, BulletList, Code, CustomBlock, CustomNode, Document, Emphasis, FencedCodeBlock,
    HardLineBreak, Heading, HtmlBlock, HtmlInline, Image, IndentedCodeBlock, Link,
    LinkReferenceDefinition, ListBlock, ListItem, OrderedList, Paragraph, SoftLineBreak,
    SourceSpan, StrongEmphasis, Text, ThematicBreak, Visitor,
};

macro_rules! node_data {
    ($($class:ident($data:ty) $as_class:ident,)*) => {
        /// What a node is, with the fields of its class. Matching on it is Java's `instanceof`.
        pub enum NodeData<'a> {
            $($class($data),)*
            CustomBlock(Box<dyn CustomBlock>),
            CustomNode(Box<dyn CustomNode>),
        }

        $(
            impl<'a> From<$data> for NodeData<'a> {
                fn from(data: $data) -> Self {
                    Self::$class(data)
                }
            }
        )*

        impl<'a> Node<'a> {
            $(
                pub fn $as_class(&self) -> Option<&$data> {
                    match &self.data {
                        NodeData::$class(data) => Some(data),
                        _ => None,
                    }
                }
            )*
        }
    };
}

node_data! {
    BlockQuote(BlockQuote) as_block_quote,
    BulletList(BulletList<'a>) as_bullet_list,
    Code(Code<'a>) as_code,
    Document(Document) as_document,
    Emphasis(Emphasis<'a>) as_emphasis,
    FencedCodeBlock(FencedCodeBlock<'a>) as_fenced_code_block,
    HardLineBreak(HardLineBreak) as_hard_line_break,
    Heading(Heading) as_heading,
    ThematicBreak(ThematicBreak<'a>) as_thematic_break,
    HtmlInline(HtmlInline<'a>) as_html_inline,
    HtmlBlock(HtmlBlock<'a>) as_html_block,
    Image(Image<'a>) as_image,
    IndentedCodeBlock(IndentedCodeBlock<'a>) as_indented_code_block,
    Link(Link<'a>) as_link,
    ListItem(ListItem) as_list_item,
    OrderedList(OrderedList<'a>) as_ordered_list,
    Paragraph(Paragraph) as_paragraph,
    SoftLineBreak(SoftLineBreak) as_soft_line_break,
    StrongEmphasis(StrongEmphasis<'a>) as_strong_emphasis,
    Text(Text<'a>) as_text,
    LinkReferenceDefinition(LinkReferenceDefinition<'a>) as_link_reference_definition,
}

/// The base class of all CommonMark AST nodes (blocks and inlines).
///
/// A node can have multiple children, and a parent (except for the root node).
pub struct Node<'a> {
    parent: Cell<Option<&'a Node<'a>>>,
    first_child: Cell<Option<&'a Node<'a>>>,
    last_child: Cell<Option<&'a Node<'a>>>,
    prev: Cell<Option<&'a Node<'a>>>,
    next: Cell<Option<&'a Node<'a>>>,
    source_spans: RefCell<Vec<SourceSpan>>,
    data: NodeData<'a>,
}

impl<'a> Node<'a> {
    pub(crate) fn new(data: NodeData<'a>) -> Self {
        Self {
            parent: Cell::new(None),
            first_child: Cell::new(None),
            last_child: Cell::new(None),
            prev: Cell::new(None),
            next: Cell::new(None),
            source_spans: RefCell::new(Vec::new()),
            data,
        }
    }

    pub fn data(&self) -> &NodeData<'a> {
        &self.data
    }

    /// The list, if this is a [`BulletList`] or an [`OrderedList`].
    pub fn as_list_block(&self) -> Option<&ListBlock> {
        match &self.data {
            NodeData::BulletList(bullet_list) => Some(&bullet_list.list_block),
            NodeData::OrderedList(ordered_list) => Some(&ordered_list.list_block),
            _ => None,
        }
    }

    pub fn accept<V: Visitor<'a> + ?Sized>(&'a self, visitor: &mut V) {
        match &self.data {
            NodeData::BlockQuote(block_quote) => block_quote.accept(self, visitor),
            NodeData::BulletList(bullet_list) => bullet_list.accept(self, visitor),
            NodeData::Code(code) => code.accept(self, visitor),
            NodeData::Document(document) => document.accept(self, visitor),
            NodeData::Emphasis(emphasis) => emphasis.accept(self, visitor),
            NodeData::FencedCodeBlock(fenced_code_block) => fenced_code_block.accept(self, visitor),
            NodeData::HardLineBreak(hard_line_break) => hard_line_break.accept(self, visitor),
            NodeData::Heading(heading) => heading.accept(self, visitor),
            NodeData::ThematicBreak(thematic_break) => thematic_break.accept(self, visitor),
            NodeData::HtmlInline(html_inline) => html_inline.accept(self, visitor),
            NodeData::HtmlBlock(html_block) => html_block.accept(self, visitor),
            NodeData::Image(image) => image.accept(self, visitor),
            NodeData::IndentedCodeBlock(indented_code_block) => {
                indented_code_block.accept(self, visitor)
            }
            NodeData::Link(link) => link.accept(self, visitor),
            NodeData::ListItem(list_item) => list_item.accept(self, visitor),
            NodeData::OrderedList(ordered_list) => ordered_list.accept(self, visitor),
            NodeData::Paragraph(paragraph) => paragraph.accept(self, visitor),
            NodeData::SoftLineBreak(soft_line_break) => soft_line_break.accept(self, visitor),
            NodeData::StrongEmphasis(strong_emphasis) => strong_emphasis.accept(self, visitor),
            NodeData::Text(text) => text.accept(self, visitor),
            NodeData::LinkReferenceDefinition(link_reference_definition) => {
                link_reference_definition.accept(self, visitor)
            }
            NodeData::CustomBlock(custom_block) => custom_block.accept(self, visitor),
            NodeData::CustomNode(custom_node) => custom_node.accept(self, visitor),
        }
    }

    pub fn get_next(&self) -> Option<&'a Node<'a>> {
        self.next.get()
    }

    pub fn get_previous(&self) -> Option<&'a Node<'a>> {
        self.prev.get()
    }

    pub fn get_first_child(&self) -> Option<&'a Node<'a>> {
        self.first_child.get()
    }

    pub fn get_last_child(&self) -> Option<&'a Node<'a>> {
        self.last_child.get()
    }

    pub fn get_parent(&self) -> Option<&'a Node<'a>> {
        self.parent.get()
    }

    fn set_parent(&self, parent: &'a Node<'a>) {
        if self.is_block() {
            Self::check_block_parent(parent);
        }
        self.parent.set(Some(parent));
    }

    /// # Panics
    ///
    /// If the child is a block and this is not.
    pub fn append_child(&'a self, child: &'a Node<'a>) {
        child.unlink();
        child.set_parent(self);
        if let Some(last_child) = self.last_child.get() {
            last_child.next.set(Some(child));
            child.prev.set(Some(last_child));
            self.last_child.set(Some(child));
        } else {
            self.first_child.set(Some(child));
            self.last_child.set(Some(child));
        }
    }

    /// # Panics
    ///
    /// If the child is a block and this is not.
    pub fn prepend_child(&'a self, child: &'a Node<'a>) {
        child.unlink();
        child.set_parent(self);
        if let Some(first_child) = self.first_child.get() {
            first_child.prev.set(Some(child));
            child.next.set(Some(first_child));
            self.first_child.set(Some(child));
        } else {
            self.first_child.set(Some(child));
            self.last_child.set(Some(child));
        }
    }

    pub fn unlink(&self) {
        if let Some(prev) = self.prev.get() {
            prev.next.set(self.next.get());
        } else if let Some(parent) = self.parent.get() {
            parent.first_child.set(self.next.get());
        }
        if let Some(next) = self.next.get() {
            next.prev.set(self.prev.get());
        } else if let Some(parent) = self.parent.get() {
            parent.last_child.set(self.prev.get());
        }
        self.parent.set(None);
        self.next.set(None);
        self.prev.set(None);
    }

    /// Inserts the `sibling` node after this node.
    ///
    /// # Panics
    ///
    /// If this is the last sibling and has no parent.
    pub fn insert_after(&'a self, sibling: &'a Node<'a>) {
        sibling.unlink();
        sibling.next.set(self.next.get());
        if let Some(next) = sibling.next.get() {
            next.prev.set(Some(sibling));
        }
        sibling.prev.set(Some(self));
        self.next.set(Some(sibling));
        sibling.parent.set(self.parent.get());
        if sibling.next.get().is_none() {
            sibling.parent.get().expect("node must have a parent").last_child.set(Some(sibling));
        }
    }

    /// Inserts the `sibling` node before this node.
    ///
    /// # Panics
    ///
    /// If this is the first sibling and has no parent.
    pub fn insert_before(&'a self, sibling: &'a Node<'a>) {
        sibling.unlink();
        sibling.prev.set(self.prev.get());
        if let Some(prev) = sibling.prev.get() {
            prev.next.set(Some(sibling));
        }
        sibling.next.set(Some(self));
        self.prev.set(Some(sibling));
        sibling.parent.set(self.parent.get());
        if sibling.prev.get().is_none() {
            sibling.parent.get().expect("node must have a parent").first_child.set(Some(sibling));
        }
    }

    /// The source spans of this node if included by the parser, an empty list otherwise.
    pub fn get_source_spans(&self) -> Ref<'_, [SourceSpan]> {
        Ref::map(self.source_spans.borrow(), Vec::as_slice)
    }

    /// Replace the current source spans with the provided list.
    pub fn set_source_spans(&self, source_spans: Vec<SourceSpan>) {
        self.source_spans.replace(source_spans);
    }

    /// Add a source span to the end of the list.
    pub fn add_source_span(&self, source_span: SourceSpan) {
        self.source_spans.borrow_mut().push(source_span);
    }

    fn get_simple_name(&self) -> &'static str {
        match &self.data {
            NodeData::BlockQuote(_) => "BlockQuote",
            NodeData::BulletList(_) => "BulletList",
            NodeData::Code(_) => "Code",
            NodeData::Document(_) => "Document",
            NodeData::Emphasis(_) => "Emphasis",
            NodeData::FencedCodeBlock(_) => "FencedCodeBlock",
            NodeData::HardLineBreak(_) => "HardLineBreak",
            NodeData::Heading(_) => "Heading",
            NodeData::ThematicBreak(_) => "ThematicBreak",
            NodeData::HtmlInline(_) => "HtmlInline",
            NodeData::HtmlBlock(_) => "HtmlBlock",
            NodeData::Image(_) => "Image",
            NodeData::IndentedCodeBlock(_) => "IndentedCodeBlock",
            NodeData::Link(_) => "Link",
            NodeData::ListItem(_) => "ListItem",
            NodeData::OrderedList(_) => "OrderedList",
            NodeData::Paragraph(_) => "Paragraph",
            NodeData::SoftLineBreak(_) => "SoftLineBreak",
            NodeData::StrongEmphasis(_) => "StrongEmphasis",
            NodeData::Text(_) => "Text",
            NodeData::LinkReferenceDefinition(_) => "LinkReferenceDefinition",
            NodeData::CustomBlock(custom_block) => custom_block.get_simple_name(),
            NodeData::CustomNode(custom_node) => custom_node.get_simple_name(),
        }
    }

    fn to_string_attributes(&self) -> String {
        match &self.data {
            NodeData::Image(image) => image.to_string_attributes(),
            NodeData::Link(link) => link.to_string_attributes(),
            NodeData::Text(text) => text.to_string_attributes(),
            NodeData::CustomBlock(custom_block) => custom_block.to_string_attributes(),
            NodeData::CustomNode(custom_node) => custom_node.to_string_attributes(),
            _ => String::new(),
        }
    }
}

impl fmt::Display for Node<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{{{}}}", self.get_simple_name(), self.to_string_attributes())
    }
}

impl fmt::Debug for Node<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// Nodes are equal by identity, as in Java.
impl PartialEq for Node<'_> {
    fn eq(&self, other: &Self) -> bool {
        ptr::eq(self, other)
    }
}

impl Eq for Node<'_> {}
