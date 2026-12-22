use std::sync::Arc;

use crate::{
    Arena,
    node::LinkReferenceDefinition,
    parser::{InlineParserContext, delimiter::DelimiterProcessor},
};

use super::link_reference_definitions::LinkReferenceDefinitions;

pub struct InlineParserContextImpl<'c, 'a> {
    arena: &'a Arena<'a>,
    delimiter_processors: &'c [Arc<dyn DelimiterProcessor>],
    link_reference_definitions: &'c LinkReferenceDefinitions<'a>,
}

impl<'c, 'a> InlineParserContextImpl<'c, 'a> {
    pub fn new(
        arena: &'a Arena<'a>,
        delimiter_processors: &'c [Arc<dyn DelimiterProcessor>],
        link_reference_definitions: &'c LinkReferenceDefinitions<'a>,
    ) -> Self {
        Self { arena, delimiter_processors, link_reference_definitions }
    }
}

impl<'a> InlineParserContext<'a> for InlineParserContextImpl<'_, 'a> {
    fn arena(&self) -> &'a Arena<'a> {
        self.arena
    }

    fn get_custom_delimiter_processors(&self) -> &[Arc<dyn DelimiterProcessor>] {
        self.delimiter_processors
    }

    fn get_link_reference_definition(
        &self,
        label: &str,
    ) -> Option<&'a LinkReferenceDefinition<'a>> {
        self.link_reference_definitions.get(label)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use crate::{
        Arena,
        internal::inline_parser_impl::InlineParserImpl,
        node::{LinkReferenceDefinition, Node},
        parser::{
            InlineParser, InlineParserContext, InlineParserFactory, Parser, SourceLines,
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

        fn get_custom_delimiter_processors(&self) -> &[Arc<dyn DelimiterProcessor>] {
            self.inline_parser_context.get_custom_delimiter_processors()
        }

        fn get_link_reference_definition(
            &self,
            label: &str,
        ) -> Option<&'a LinkReferenceDefinition<'a>> {
            self.lookups.lock().unwrap().push(label.to_string());
            self.inline_parser_context.get_link_reference_definition(label)
        }
    }
}
