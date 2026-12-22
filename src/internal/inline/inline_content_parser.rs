use super::{inline_parser_state::InlineParserState, parsed_inline::ParsedInline};

pub trait InlineContentParser: Sync {
    fn try_parse<'a>(
        &self,
        inline_parser_state: &mut dyn InlineParserState<'a>,
    ) -> Option<ParsedInline<'a>>;
}
