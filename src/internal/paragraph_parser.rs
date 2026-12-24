use std::{
    any::TypeId,
    cell::{Ref, RefCell},
};

use crate::{
    Arena,
    node::{DefinitionMap, LinkReferenceDefinition, Node, Paragraph, SourceSpan},
    parser::{
        InlineParser, SourceLine, SourceLines,
        block::{AbstractBlockParser, BlockContinue, ParserState},
    },
};

use super::link_reference_definition_parser::LinkReferenceDefinitionParser;

pub struct ParagraphParser<'a> {
    block: &'a Node<'a>,
    link_reference_definition_parser: RefCell<LinkReferenceDefinitionParser<'a>>,
}

impl<'a> AbstractBlockParser<'a> for ParagraphParser<'a> {
    fn can_have_lazy_continuation_lines(&self) -> bool {
        true
    }

    fn get_block(&self) -> &'a Node<'a> {
        self.block
    }

    fn try_continue(&self, state: &dyn ParserState<'a>) -> Option<BlockContinue> {
        if state.is_blank() {
            BlockContinue::none()
        } else {
            BlockContinue::at_index(state.get_index())
        }
    }

    fn add_line(&self, line: SourceLine<'a>) {
        self.link_reference_definition_parser.borrow_mut().parse(line);
    }

    fn add_source_span(&self, source_span: SourceSpan) {
        // Some source spans might belong to link reference definitions, others to the paragraph.
        // The parser will handle that.
        self.link_reference_definition_parser.borrow_mut().add_source_span(source_span);
    }

    fn get_definitions(&self) -> Vec<DefinitionMap<'a>> {
        let mut map = DefinitionMap::new(TypeId::of::<LinkReferenceDefinition>());
        for node in self.link_reference_definition_parser.borrow_mut().get_definitions() {
            if let Some(def) = node.as_link_reference_definition() {
                map.put_if_absent(def.get_label(), node);
            }
        }
        vec![map]
    }

    fn close_block(&self) {
        let mut link_reference_definition_parser =
            self.link_reference_definition_parser.borrow_mut();
        for def in link_reference_definition_parser.get_definitions() {
            self.block.insert_before(def);
        }

        if link_reference_definition_parser.get_paragraph_lines().is_empty() {
            self.block.unlink();
        } else {
            self.block.set_source_spans(
                link_reference_definition_parser.get_paragraph_source_spans().to_vec(),
            );
        }
    }

    fn parse_inlines(&self, inline_parser: &mut dyn InlineParser<'a>) {
        let lines = self.get_paragraph_lines().clone();
        if !lines.is_empty() {
            inline_parser.parse(lines, self.block);
        }
    }

    fn as_paragraph_parser(&self) -> Option<&ParagraphParser<'a>> {
        Some(self)
    }
}

impl<'a> ParagraphParser<'a> {
    pub fn new(arena: &'a Arena<'a>) -> Self {
        Self {
            block: arena.alloc(Paragraph),
            link_reference_definition_parser: RefCell::new(LinkReferenceDefinitionParser::new(
                arena,
            )),
        }
    }

    pub fn get_paragraph_lines(&self) -> Ref<'_, SourceLines<'a>> {
        Ref::map(
            self.link_reference_definition_parser.borrow(),
            LinkReferenceDefinitionParser::get_paragraph_lines,
        )
    }

    pub fn remove_lines(&self, lines: usize) -> Vec<SourceSpan> {
        self.link_reference_definition_parser.borrow_mut().remove_lines(lines)
    }
}
