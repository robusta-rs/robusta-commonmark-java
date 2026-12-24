use super::{InlineParser, InlineParserContext};

/// Factory for custom inline parser.
pub trait InlineParserFactory: Send + Sync {
    /// Create an [`InlineParser`] to use for parsing inlines. This is called once per parsed document.
    fn create<'c, 'a: 'c>(
        &'c self,
        inline_parser_context: &'c dyn InlineParserContext<'a>,
    ) -> Box<dyn InlineParser<'a> + 'c>;
}
