use std::rc::Rc;

use crate::parser::block::BlockParser;

pub struct BlockStartImpl<'a> {
    block_parsers: Vec<Rc<dyn BlockParser<'a> + 'a>>,
    new_index: Option<usize>,
    new_column: Option<usize>,
    replace_active_block_parser: bool,
    replace_paragraph_lines: usize,
}

impl<'a> BlockStartImpl<'a> {
    pub fn new(block_parsers: Vec<Rc<dyn BlockParser<'a> + 'a>>) -> Self {
        Self {
            block_parsers,
            new_index: None,
            new_column: None,
            replace_active_block_parser: false,
            replace_paragraph_lines: 0,
        }
    }

    pub fn get_block_parsers(self) -> Vec<Rc<dyn BlockParser<'a> + 'a>> {
        self.block_parsers
    }

    pub fn get_new_index(&self) -> Option<usize> {
        self.new_index
    }

    pub fn get_new_column(&self) -> Option<usize> {
        self.new_column
    }

    pub fn is_replace_active_block_parser(&self) -> bool {
        self.replace_active_block_parser
    }

    pub fn get_replace_paragraph_lines(&self) -> usize {
        self.replace_paragraph_lines
    }

    pub fn at_index(mut self, new_index: usize) -> Self {
        self.new_index = Some(new_index);
        self
    }

    pub fn at_column(mut self, new_column: usize) -> Self {
        self.new_column = Some(new_column);
        self
    }

    pub fn replace_active_block_parser(mut self) -> Self {
        self.replace_active_block_parser = true;
        self
    }

    pub fn replace_paragraph_lines(mut self, lines: usize) -> Self {
        assert!(lines >= 1, "Lines must be >= 1");
        self.replace_paragraph_lines = lines;
        self
    }
}
