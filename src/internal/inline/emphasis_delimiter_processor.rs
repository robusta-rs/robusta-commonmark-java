use crate::{
    Arena,
    node::{Emphasis, Nodes, SourceSpans, StrongEmphasis},
    parser::delimiter::{DelimiterProcessor, DelimiterRun},
};

pub struct EmphasisDelimiterProcessor {
    delimiter_char: char,
}

impl EmphasisDelimiterProcessor {
    pub const fn new(delimiter_char: char) -> Self {
        Self { delimiter_char }
    }
}

impl DelimiterProcessor for EmphasisDelimiterProcessor {
    fn get_opening_character(&self) -> char {
        self.delimiter_char
    }

    fn get_closing_character(&self) -> char {
        self.delimiter_char
    }

    fn get_min_length(&self) -> usize {
        1
    }

    fn process<'a>(
        &self,
        arena: &'a Arena<'a>,
        opening_run: &dyn DelimiterRun<'a>,
        closing_run: &dyn DelimiterRun<'a>,
    ) -> usize {
        // "multiple of 3" rule for internal delimiter runs
        if (opening_run.can_close() || closing_run.can_open())
            && closing_run.original_length() % 3 != 0
            && (opening_run.original_length() + closing_run.original_length()) % 3 == 0
        {
            return 0;
        }

        // calculate actual number of delimiters used from this closer
        let (used_delimiters, emphasis) = if opening_run.length() >= 2 && closing_run.length() >= 2
        {
            let delimiter = arena.alloc_str(String::from_iter([self.delimiter_char; 2]));
            (2, arena.alloc(StrongEmphasis::new(delimiter)))
        } else {
            let delimiter = arena.alloc_str(self.delimiter_char.to_string());
            (1, arena.alloc(Emphasis::new(delimiter)))
        };

        let mut source_spans = SourceSpans::empty();
        source_spans.add_all_from(opening_run.get_openers(used_delimiters));

        let opener = opening_run.get_opener();
        for node in Nodes::between(opener, closing_run.get_closer()) {
            emphasis.append_child(node);
            source_spans.add_all(&node.get_source_spans());
        }

        source_spans.add_all_from(closing_run.get_closers(used_delimiters));

        emphasis.set_source_spans(source_spans.get_source_spans());
        opener.insert_after(emphasis);

        used_delimiters
    }
}
