use super::{InlineParserState, ParsedInline};

/// Parser for a type of inline content. Registered via a
/// [`InlineContentParserFactory`](super::InlineContentParserFactory) and created by its
/// [`create`](super::InlineContentParserFactory::create) method. The lifetime of this is tied to each inline content
/// snippet that is parsed, as a new instance is created for each.
pub trait InlineContentParser {
    /// Try to parse inline content starting from the current position. Note that the character at the current position
    /// is one of the [trigger characters](super::InlineContentParserFactory::get_trigger_characters) of the factory that
    /// created this parser.
    ///
    /// For a given inline content snippet that is being parsed, this method can be called multiple times: each time a
    /// trigger character is encountered.
    ///
    /// The result can indicate that this parser is not interested, or that parsing was successful.
    fn try_parse<'a>(
        &mut self,
        inline_parser_state: &mut dyn InlineParserState<'a>,
    ) -> Option<ParsedInline<'a>>;
}
