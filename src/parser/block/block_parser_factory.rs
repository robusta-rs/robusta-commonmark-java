use super::{BlockStart, MatchedBlockParser, ParserState};

/// Parser factory for a block node for determining when a block starts.
pub trait BlockParserFactory: Send + Sync {
    fn try_start<'a>(
        &self,
        state: &dyn ParserState<'a>,
        matched_block_parser: &dyn MatchedBlockParser<'a>,
    ) -> Option<BlockStart<'a>>;
}
