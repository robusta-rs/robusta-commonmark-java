use std::{any::TypeId, rc::Rc};

use crate::{
    Arena,
    ext::footnotes::FootnoteDefinition,
    node::{DefinitionMap, Node, NodeData},
    parser::block::{
        AbstractBlockParser, BlockContinue, BlockParserFactory, BlockStart, MatchedBlockParser,
        ParserState,
    },
    text::Characters,
};

/// Parser for a single [`FootnoteDefinition`] block.
pub struct FootnoteBlockParser<'a> {
    label: &'a str,
    block: &'a Node<'a>,
}

impl<'a> FootnoteBlockParser<'a> {
    fn new(arena: &'a Arena<'a>, label: &'a str) -> Self {
        let block = FootnoteDefinition::new(label.to_string());
        Self { label, block: arena.alloc(NodeData::CustomBlock(Box::new(block))) }
    }
}

impl<'a> AbstractBlockParser<'a> for FootnoteBlockParser<'a> {
    fn get_block(&self) -> &'a Node<'a> {
        self.block
    }

    fn is_container(&self) -> bool {
        true
    }

    fn can_contain(&self, _child_block: &'a Node<'a>) -> bool {
        true
    }

    fn try_continue(&self, parser_state: &dyn ParserState<'a>) -> Option<BlockContinue> {
        if parser_state.get_indent() >= 4 {
            // It looks like content needs to be indented by 4 so that it's part of a footnote (instead of starting a new block).
            BlockContinue::at_column(4)
        } else if parser_state.is_blank() {
            // A blank line doesn't finish a footnote yet. If there's another line with indent >= 4 after it,
            // that should result in another paragraph in this footnote definition.
            BlockContinue::at_index(parser_state.get_index())
        } else {
            // We're not continuing to give other block parsers a chance to interrupt this definition.
            // But if no other block parser applied (including another FootnotesBlockParser), we will
            // accept the line via lazy continuation (same as a block quote).
            BlockContinue::none()
        }
    }

    fn get_definitions(&self) -> Vec<DefinitionMap<'a>> {
        let mut map = DefinitionMap::new(TypeId::of::<FootnoteDefinition>());
        map.put_if_absent(self.label, self.block);
        vec![map]
    }
}

pub struct Factory;

impl BlockParserFactory for Factory {
    fn try_start<'a>(
        &self,
        state: &dyn ParserState<'a>,
        _matched_block_parser: &dyn MatchedBlockParser<'a>,
    ) -> Option<BlockStart<'a>> {
        if state.get_indent() >= 4 {
            return BlockStart::none();
        }
        let mut index = state.get_next_non_space_index();
        let content = state.get_line().get_content();
        let bytes = content.as_bytes();
        if bytes[index] != b'[' || index + 1 >= bytes.len() {
            return BlockStart::none();
        }
        index += 1;
        if bytes[index] != b'^' || index + 1 >= bytes.len() {
            return BlockStart::none();
        }
        // Now at first label character (if any)
        index += 1;
        let label_start = index;

        for index in label_start..bytes.len() {
            match bytes[index] {
                b']' => {
                    if index > label_start && bytes.get(index + 1) == Some(&b':') {
                        let label = &content[label_start..index];
                        // After the colon, any number of spaces is skipped (not part of the content)
                        let after_spaces =
                            Characters::skip_space_tab(content, index + 2, content.len());
                        let block_parser = FootnoteBlockParser::new(state.arena(), label);
                        return Some(
                            BlockStart::of(vec![Rc::new(block_parser)]).at_index(after_spaces),
                        );
                    }
                    return BlockStart::none();
                }
                b' ' | b'\r' | b'\n' | b'\0' | b'\t' => return BlockStart::none(),
                _ => {}
            }
        }

        BlockStart::none()
    }
}
