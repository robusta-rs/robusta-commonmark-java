use crate::{
    Arena,
    ext::ins::Ins,
    node::{NodeData, Nodes, SourceSpans},
    parser::delimiter::{DelimiterProcessor, DelimiterRun},
};

pub struct InsDelimiterProcessor;

impl DelimiterProcessor for InsDelimiterProcessor {
    fn get_opening_character(&self) -> char {
        '+'
    }

    fn get_closing_character(&self) -> char {
        '+'
    }

    fn get_min_length(&self) -> usize {
        2
    }

    fn process<'a>(
        &self,
        arena: &'a Arena<'a>,
        opening_run: &dyn DelimiterRun<'a>,
        closing_run: &dyn DelimiterRun<'a>,
    ) -> usize {
        if opening_run.length() >= 2 && closing_run.length() >= 2 {
            // Use exactly two delimiters even if we have more, and don't care about internal openers/closers.

            let opener = opening_run.get_opener();

            // Wrap nodes between delimiters in ins.
            let ins = arena.alloc(NodeData::CustomNode(Box::new(Ins)));

            let mut source_spans = SourceSpans::empty();
            source_spans.add_all_from(opening_run.get_openers(2));

            for node in Nodes::between(opener, closing_run.get_closer()) {
                ins.append_child(node);
                source_spans.add_all(&node.get_source_spans());
            }

            source_spans.add_all_from(closing_run.get_closers(2));
            ins.set_source_spans(source_spans.get_source_spans());

            opener.insert_after(ins);

            2
        } else {
            0
        }
    }
}
