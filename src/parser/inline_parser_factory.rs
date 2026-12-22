use super::{InlineParser, InlineParserContext};

/// Factory for custom inline parser.
pub trait InlineParserFactory: Send + Sync {
    fn create<'c, 'a: 'c>(
        &'c self,
        inline_parser_context: &'c dyn InlineParserContext<'a>,
    ) -> Box<dyn InlineParser<'a> + 'c>;
}
