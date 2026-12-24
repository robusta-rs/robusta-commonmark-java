use crate::{
    Arena,
    ext::autolink::{
        AutolinkType,
        nibor::{LinkExtractor, LinkSpanImpl, LinkType, Span},
    },
    node::{AbstractVisitor, Link, Node, SourceSpan, Text},
    parser::PostProcessor,
};

pub struct AutolinkPostProcessor {
    link_extractor: LinkExtractor,
}

impl AutolinkPostProcessor {
    pub fn new(link_types: &[AutolinkType]) -> Self {
        assert!(!link_types.is_empty(), "link_types must not be empty");

        let types: Vec<_> = link_types
            .iter()
            .map(|link_type| match link_type {
                AutolinkType::Url => LinkType::Url,
                AutolinkType::Email => LinkType::Email,
                AutolinkType::Www => LinkType::Www,
            })
            .collect();

        Self { link_extractor: LinkExtractor::builder().link_types(&types).build() }
    }

    fn linkify<'a>(
        &self,
        arena: &'a Arena<'a>,
        original_text_node: &'a Node<'a>,
        text: &'a Text<'a>,
    ) {
        let literal = text.get_literal();

        let mut last_node = original_text_node;
        let source_span = match *original_text_node.get_source_spans() {
            [source_span] => Some(source_span),
            _ => None,
        };

        let mut spans = self.link_extractor.extract_spans(literal).peekable();
        while let Some(span) = spans.next() {
            if last_node == original_text_node
                && spans.peek().is_none()
                && !matches!(span, Span::Link(_))
            {
                // Didn't find any links, don't bother changing existing node.
                return;
            }

            let text_node = create_text_node(arena, literal, &span, source_span);
            if let Span::Link(link_span) = &span {
                let link_text = text_node.as_text().unwrap().get_literal();
                let destination = get_destination(arena, link_span, link_text);

                let link_node = arena.alloc(Link::new(destination, None));
                link_node.append_child(text_node);
                link_node.set_source_spans(text_node.get_source_spans().to_vec());
                last_node = insert_node(link_node, last_node);
            } else {
                last_node = insert_node(text_node, last_node);
            }
        }

        // Original node no longer needed
        original_text_node.unlink();
    }
}

impl PostProcessor for AutolinkPostProcessor {
    fn process<'a>(&self, arena: &'a Arena<'a>, node: &'a Node<'a>) -> &'a Node<'a> {
        let mut autolink_visitor = AutolinkVisitor { post_processor: self, arena, in_link: 0 };
        node.accept(&mut autolink_visitor);
        node
    }
}

fn create_text_node<'a>(
    arena: &'a Arena<'a>,
    literal: &'a str,
    span: &Span,
    source_span: Option<SourceSpan>,
) -> &'a Node<'a> {
    let begin_index = span.get_begin_index();
    let end_index = span.get_end_index();
    let text = &literal[begin_index..end_index];
    let text_node = arena.alloc(Text::new(text));
    if let Some(source_span) = source_span {
        // The literal is longer than the span when it has a replaced `\0` or an entity such as `&nGt;`. In Java, it is
        // not.
        let length = source_span.get_length();
        text_node.add_source_span(
            source_span.sub_span_to(begin_index.min(length), end_index.min(length)),
        );
    }
    text_node
}

fn get_destination<'a>(
    arena: &'a Arena<'a>,
    link_span: &LinkSpanImpl,
    link_text: &'a str,
) -> &'a str {
    match link_span.get_type() {
        LinkType::Email => arena.alloc_str(format!("mailto:{link_text}")),
        // Use http instead of https (see https://github.github.com/gfm/#extended-www-autolink)
        LinkType::Www => arena.alloc_str(format!("http://{link_text}")),
        LinkType::Url => link_text,
    }
}

fn insert_node<'a>(node: &'a Node<'a>, insert_after_node: &'a Node<'a>) -> &'a Node<'a> {
    insert_after_node.insert_after(node);
    node
}

struct AutolinkVisitor<'a, 'p> {
    post_processor: &'p AutolinkPostProcessor,
    arena: &'a Arena<'a>,
    in_link: usize,
}

impl<'a> AbstractVisitor<'a> for AutolinkVisitor<'a, '_> {
    fn visit_link(&mut self, node: &'a Node<'a>, _link: &'a Link<'a>) {
        self.in_link += 1;
        self.visit_children(node);
        self.in_link -= 1;
    }

    fn visit_text(&mut self, node: &'a Node<'a>, text: &'a Text<'a>) {
        if self.in_link == 0 {
            self.post_processor.linkify(self.arena, node, text);
        }
    }
}
