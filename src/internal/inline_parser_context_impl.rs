use std::{any::TypeId, sync::Arc};

use crate::{
    Arena,
    node::{LinkReferenceDefinition, Node},
    parser::{
        InlineParserContext,
        beta::{InlineContentParserFactory, LinkProcessor},
        delimiter::DelimiterProcessor,
    },
};

use super::definitions::Definitions;

pub struct InlineParserContextImpl<'c, 'a> {
    arena: &'a Arena<'a>,
    inline_content_parser_factories: &'c [Box<dyn InlineContentParserFactory>],
    delimiter_processors: &'c [Arc<dyn DelimiterProcessor>],
    link_processors: &'c [Box<dyn LinkProcessor>],
    link_markers: &'c [char],
    max_inline_nesting: usize,
    definitions: &'c Definitions<'a>,
}

impl<'c, 'a> InlineParserContextImpl<'c, 'a> {
    pub fn new(
        arena: &'a Arena<'a>,
        inline_content_parser_factories: &'c [Box<dyn InlineContentParserFactory>],
        delimiter_processors: &'c [Arc<dyn DelimiterProcessor>],
        link_processors: &'c [Box<dyn LinkProcessor>],
        link_markers: &'c [char],
        max_inline_nesting: usize,
        definitions: &'c Definitions<'a>,
    ) -> Self {
        Self {
            arena,
            inline_content_parser_factories,
            delimiter_processors,
            link_processors,
            link_markers,
            max_inline_nesting,
            definitions,
        }
    }
}

impl<'a> InlineParserContext<'a> for InlineParserContextImpl<'_, 'a> {
    fn arena(&self) -> &'a Arena<'a> {
        self.arena
    }

    fn get_custom_inline_content_parser_factories(&self) -> &[Box<dyn InlineContentParserFactory>] {
        self.inline_content_parser_factories
    }

    fn get_custom_delimiter_processors(&self) -> &[Arc<dyn DelimiterProcessor>] {
        self.delimiter_processors
    }

    fn get_custom_link_processors(&self) -> &[Box<dyn LinkProcessor>] {
        self.link_processors
    }

    fn get_custom_link_markers(&self) -> &[char] {
        self.link_markers
    }

    fn get_max_inline_nesting(&self) -> usize {
        self.max_inline_nesting
    }

    fn get_link_reference_definition(
        &self,
        label: &str,
    ) -> Option<&'a LinkReferenceDefinition<'a>> {
        self.get_definition(TypeId::of::<LinkReferenceDefinition>(), label)
            .and_then(Node::as_link_reference_definition)
    }

    fn get_definition(&self, r#type: TypeId, label: &str) -> Option<&'a Node<'a>> {
        self.definitions.get_definition(r#type, label)
    }
}

#[cfg(test)]
mod tests {
    use std::{
        any::TypeId,
        sync::{Arc, Mutex},
    };

    use crate::{
        Arena,
        internal::inline_parser_impl::InlineParserImpl,
        node::{LinkReferenceDefinition, Node},
        parser::{
            InlineParser, InlineParserContext, InlineParserFactory, Parser, SourceLines,
            beta::{InlineContentParserFactory, LinkProcessor},
            delimiter::DelimiterProcessor,
        },
    };

    #[test]
    fn label_should_be_original_not_normalized() {
        let lookups = Arc::new(Mutex::new(Vec::new()));
        let inline_parser_factory = CapturingInlineParserFactory { lookups: Arc::clone(&lookups) };

        let parser = Parser::builder().inline_parser_factory(inline_parser_factory).build();
        let input = "[link with special label][FooBarBaz]\n\n[foobarbaz]: /url";

        let arena = Arena::new();
        let paragraph = parser.parse(&arena, input).get_first_child().unwrap();

        // Lookup should pass original label to context
        assert_eq!(*lookups.lock().unwrap(), ["FooBarBaz"]);

        // Context should normalize label for finding reference
        let link = paragraph.get_first_child().unwrap().as_link().unwrap();
        assert_eq!(link.get_destination(), "/url");
    }

    struct CapturingInlineParserFactory {
        lookups: Arc<Mutex<Vec<String>>>,
    }

    impl InlineParserFactory for CapturingInlineParserFactory {
        fn create<'c, 'a: 'c>(
            &'c self,
            inline_parser_context: &'c dyn InlineParserContext<'a>,
        ) -> Box<dyn InlineParser<'a> + 'c> {
            Box::new(CapturingInlineParser { lookups: &self.lookups, inline_parser_context })
        }
    }

    struct CapturingInlineParser<'c, 'a> {
        lookups: &'c Mutex<Vec<String>>,
        inline_parser_context: &'c dyn InlineParserContext<'a>,
    }

    impl<'a> InlineParser<'a> for CapturingInlineParser<'_, 'a> {
        fn parse(&mut self, lines: SourceLines<'a>, node: &'a Node<'a>) {
            InlineParserImpl::new(&*self).parse(lines, node);
        }
    }

    impl<'a> InlineParserContext<'a> for CapturingInlineParser<'_, 'a> {
        fn arena(&self) -> &'a Arena<'a> {
            self.inline_parser_context.arena()
        }

        fn get_custom_inline_content_parser_factories(
            &self,
        ) -> &[Box<dyn InlineContentParserFactory>] {
            self.inline_parser_context.get_custom_inline_content_parser_factories()
        }

        fn get_custom_delimiter_processors(&self) -> &[Arc<dyn DelimiterProcessor>] {
            self.inline_parser_context.get_custom_delimiter_processors()
        }

        fn get_custom_link_processors(&self) -> &[Box<dyn LinkProcessor>] {
            self.inline_parser_context.get_custom_link_processors()
        }

        fn get_custom_link_markers(&self) -> &[char] {
            self.inline_parser_context.get_custom_link_markers()
        }

        fn get_max_inline_nesting(&self) -> usize {
            self.inline_parser_context.get_max_inline_nesting()
        }

        fn get_link_reference_definition(
            &self,
            label: &str,
        ) -> Option<&'a LinkReferenceDefinition<'a>> {
            self.get_definition(TypeId::of::<LinkReferenceDefinition>(), label)
                .and_then(Node::as_link_reference_definition)
        }

        fn get_definition(&self, r#type: TypeId, label: &str) -> Option<&'a Node<'a>> {
            self.lookups.lock().unwrap().push(label.to_string());
            self.inline_parser_context.get_definition(r#type, label)
        }
    }
}
