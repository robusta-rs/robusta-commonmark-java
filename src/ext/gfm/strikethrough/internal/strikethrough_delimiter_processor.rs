use crate::{
    Arena,
    ext::gfm::strikethrough::Strikethrough,
    node::{NodeData, Nodes, SourceSpans},
    parser::delimiter::{DelimiterProcessor, DelimiterRun},
};

#[derive(Default)]
pub struct StrikethroughDelimiterProcessor {
    require_two_tildes: bool,
}

impl StrikethroughDelimiterProcessor {
    pub fn new(require_two_tildes: bool) -> Self {
        Self { require_two_tildes }
    }
}

impl DelimiterProcessor for StrikethroughDelimiterProcessor {
    fn get_opening_character(&self) -> char {
        '~'
    }

    fn get_closing_character(&self) -> char {
        '~'
    }

    fn get_min_length(&self) -> usize {
        if self.require_two_tildes { 2 } else { 1 }
    }

    fn process<'a>(
        &self,
        arena: &'a Arena<'a>,
        opening_run: &dyn DelimiterRun<'a>,
        closing_run: &dyn DelimiterRun<'a>,
    ) -> usize {
        if opening_run.length() == closing_run.length() && opening_run.length() <= 2 {
            // GitHub only accepts either one or two delimiters, but not a mix or more than that.

            let opener = opening_run.get_opener();

            // Wrap nodes between delimiters in strikethrough.
            let literal = opener.as_text().unwrap().get_literal();
            let delimiter = literal.repeat(opening_run.length());
            let strikethrough =
                arena.alloc(NodeData::CustomNode(Box::new(Strikethrough::new(delimiter))));

            let mut source_spans = SourceSpans::empty();
            source_spans.add_all_from(opening_run.get_openers(opening_run.length()));

            for node in Nodes::between(opener, closing_run.get_closer()) {
                strikethrough.append_child(node);
                source_spans.add_all(&node.get_source_spans());
            }

            source_spans.add_all_from(closing_run.get_closers(closing_run.length()));
            strikethrough.set_source_spans(source_spans.get_source_spans());

            opener.insert_after(strikethrough);

            opening_run.length()
        } else {
            0
        }
    }
}
