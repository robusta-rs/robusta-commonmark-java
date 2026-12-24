use super::InlineContentParser;

/// A factory for extending inline content parsing.
///
/// See [`Builder::custom_inline_content_parser_factory`](crate::parser::Builder::custom_inline_content_parser_factory)
/// for how to register it.
pub trait InlineContentParserFactory: Send + Sync {
    /// An inline content parser needs to have a special "trigger" character which activates it. When this character is
    /// encountered during inline parsing, [`InlineContentParser::try_parse`] is called with the current parser state.
    /// It can also register for more than one trigger character.
    fn get_trigger_characters(&self) -> &[char];

    /// Create an [`InlineContentParser`] that will do the parsing. Create is called once per text snippet of inline
    /// content inside block structures, and then called each time a trigger character is encountered.
    fn create(&self) -> Box<dyn InlineContentParser>;
}
