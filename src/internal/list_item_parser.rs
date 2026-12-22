use std::cell::Cell;

use crate::{
    Arena,
    node::{ListItem, Node},
    parser::block::{AbstractBlockParser, BlockContinue, ParserState},
};

pub struct ListItemParser<'a> {
    block: &'a Node<'a>,

    /// Minimum number of columns that the content has to be indented (relative to the containing block) to be part of
    /// this list item.
    content_indent: usize,

    had_blank_line: Cell<bool>,
}

impl<'a> ListItemParser<'a> {
    pub fn new(arena: &'a Arena<'a>, marker_indent: usize, content_indent: usize) -> Self {
        let block = ListItem::default();
        block.set_marker_indent(Some(marker_indent));
        block.set_content_indent(Some(content_indent));
        Self { block: arena.alloc(block), content_indent, had_blank_line: Cell::new(false) }
    }
}

impl<'a> AbstractBlockParser<'a> for ListItemParser<'a> {
    fn is_container(&self) -> bool {
        true
    }

    fn can_contain(&self, _child_block: &'a Node<'a>) -> bool {
        if self.had_blank_line.get() {
            // We saw a blank line in this list item, that means the list block is loose.
            //
            // spec: if any of its constituent list items directly contain two block-level elements with a blank line
            // between them
            if let Some(list_block) = self.block.get_parent().and_then(Node::as_list_block) {
                list_block.set_tight(false);
            }
        }
        true
    }

    fn get_block(&self) -> &'a Node<'a> {
        self.block
    }

    fn try_continue(&self, state: &dyn ParserState<'a>) -> Option<BlockContinue> {
        if state.is_blank() {
            if self.block.get_first_child().is_none() {
                // Blank line after empty list item
                return BlockContinue::none();
            }
            let active_block = state.get_active_block_parser().get_block();
            // If the active block is a code block, blank lines in it should not affect if the list is tight.
            self.had_blank_line.set(
                active_block.as_paragraph().is_some() || active_block.as_list_item().is_some(),
            );
            return BlockContinue::at_index(state.get_next_non_space_index());
        }

        if state.get_indent() >= self.content_indent {
            BlockContinue::at_column(state.get_column() + self.content_indent)
        } else {
            // Note: We'll hit this case for lazy continuation lines, they will get added later.
            BlockContinue::none()
        }
    }
}
