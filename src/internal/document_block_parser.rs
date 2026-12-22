use crate::{
    Arena,
    node::{Document, Node},
    parser::{
        SourceLine,
        block::{AbstractBlockParser, BlockContinue, ParserState},
    },
};

pub struct DocumentBlockParser<'a> {
    document: &'a Node<'a>,
}

impl<'a> DocumentBlockParser<'a> {
    pub fn new(arena: &'a Arena<'a>) -> Self {
        Self { document: arena.alloc(Document) }
    }
}

impl<'a> AbstractBlockParser<'a> for DocumentBlockParser<'a> {
    fn is_container(&self) -> bool {
        true
    }

    fn can_contain(&self, _block: &'a Node<'a>) -> bool {
        true
    }

    fn get_block(&self) -> &'a Node<'a> {
        self.document
    }

    fn try_continue(&self, state: &dyn ParserState<'a>) -> Option<BlockContinue> {
        BlockContinue::at_index(state.get_index())
    }

    fn add_line(&self, _line: SourceLine<'a>) {}
}
