use std::sync::Arc;

use crate::{
    Arena,
    parser::delimiter::{DelimiterProcessor, DelimiterRun},
};

/// An implementation of [`DelimiterProcessor`] that dispatches all calls to two or more other delimiter processors
/// depending on the length of the delimiter run. All child delimiter processors must have different minimum
/// lengths. A given delimiter run is dispatched to the child with the largest acceptable minimum length. If no
/// child is applicable, the one with the largest minimum length is chosen.
pub struct StaggeredDelimiterProcessor {
    delim: char,
    min_length: usize,
    processors: Vec<Arc<dyn DelimiterProcessor>>, // in reverse get_min_length order
}

impl StaggeredDelimiterProcessor {
    pub fn new(delim: char) -> Self {
        Self { delim, min_length: 0, processors: Vec::new() }
    }

    pub fn add(&mut self, dp: Arc<dyn DelimiterProcessor>) {
        let len = dp.get_min_length();
        for (i, p) in self.processors.iter().enumerate() {
            let p_len = p.get_min_length();
            assert!(
                len != p_len,
                "Cannot add two delimiter processors for char '{}' and minimum length {len}",
                self.delim
            );
            if len > p_len {
                self.processors.insert(i, dp);
                return;
            }
        }
        self.processors.push(dp);
        self.min_length = len;
    }

    fn find_processor(&self, len: usize) -> &dyn DelimiterProcessor {
        let processor = self.processors.iter().find(|p| p.get_min_length() <= len);
        &**processor.unwrap_or(&self.processors[0])
    }
}

impl DelimiterProcessor for StaggeredDelimiterProcessor {
    fn get_opening_character(&self) -> char {
        self.delim
    }

    fn get_closing_character(&self) -> char {
        self.delim
    }

    fn get_min_length(&self) -> usize {
        self.min_length
    }

    fn process<'a>(
        &self,
        arena: &'a Arena<'a>,
        opening_run: &dyn DelimiterRun<'a>,
        closing_run: &dyn DelimiterRun<'a>,
    ) -> usize {
        self.find_processor(opening_run.length()).process(arena, opening_run, closing_run)
    }
}
