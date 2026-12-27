use std::{cell::Cell, rc::Rc};

use crate::{
    Arena,
    node::{BulletList, ListBlock, Node, NodeData, OrderedList},
    parser::block::{
        AbstractBlockParser, BlockContinue, BlockParserFactory, BlockStart, MatchedBlockParser,
        ParserState,
    },
};

use super::{list_item_parser::ListItemParser, util::parsing::Parsing};

pub struct ListBlockParser<'a> {
    block: &'a Node<'a>,

    had_blank_line: Cell<bool>,
    lines_after_blank: Cell<usize>,
}

impl<'a> ListBlockParser<'a> {
    fn new(block: &'a Node<'a>) -> Self {
        Self { block, had_blank_line: Cell::new(false), lines_after_blank: Cell::new(0) }
    }
}

impl<'a> AbstractBlockParser<'a> for ListBlockParser<'a> {
    fn is_container(&self) -> bool {
        true
    }

    fn can_contain(&self, child_block: &'a Node<'a>) -> bool {
        if child_block.as_list_item().is_some() {
            // Another list item is added to this list block. If the previous line was blank, that means this list block
            // is "loose" (not tight).
            //
            // spec: A list is loose if any of its constituent list items are separated by blank lines
            if self.had_blank_line.get() && self.lines_after_blank.get() == 1 {
                list_block(self.block).set_tight(false);
                self.had_blank_line.set(false);
            }
            true
        } else {
            false
        }
    }

    fn get_block(&self) -> &'a Node<'a> {
        self.block
    }

    fn try_continue(&self, state: &dyn ParserState<'a>) -> Option<BlockContinue> {
        if state.is_blank() {
            self.had_blank_line.set(true);
            self.lines_after_blank.set(0);
        } else if self.had_blank_line.get() {
            self.lines_after_blank.update(|lines| lines + 1);
        }
        // List blocks themselves don't have any markers, only list items. So try to stay in the list.
        // If there is a block start other than list item, canContain makes sure that this list is closed.
        BlockContinue::at_index(state.get_index())
    }

    fn as_list_block_parser(&self) -> Option<&ListBlockParser<'a>> {
        Some(self)
    }
}

fn list_block<'a>(node: &'a Node<'a>) -> &'a ListBlock {
    node.as_list_block().expect("created as a list")
}

impl<'a> ListBlockParser<'a> {
    /// Parse a list marker and return data on the marker or `None`.
    fn parse_list(
        arena: &'a Arena<'a>,
        line: &'a str,
        marker_index: usize,
        marker_column: usize,
        in_paragraph: bool,
    ) -> Option<ListData<'a>> {
        let list_marker = Self::parse_list_marker(arena, line, marker_index)?;
        let list_block = list_marker.list_block;

        let index_after_marker = list_marker.index_after_marker;
        let marker_length = index_after_marker - marker_index;
        // marker doesn't include tabs, so counting them as columns directly is ok
        let column_after_marker = marker_column + marker_length;
        // the column within the line where the content starts
        let mut content_column = column_after_marker;

        // See at which column the content starts if there is content
        let mut has_content = false;
        for b in &line.as_bytes()[index_after_marker..] {
            match b {
                b'\t' => content_column += Parsing::columns_to_next_tab_stop(content_column),
                b' ' => content_column += 1,
                _ => {
                    has_content = true;
                    break;
                }
            }
        }

        if in_paragraph {
            // If the list item is ordered, the start number must be 1 to interrupt a paragraph.
            if list_block
                .as_ordered_list()
                .is_some_and(|list| list.get_marker_start_number() != Some(1))
            {
                return None;
            }
            // Empty list item can not interrupt a paragraph.
            if !has_content {
                return None;
            }
        }

        if !has_content || content_column - column_after_marker > Parsing::CODE_BLOCK_INDENT {
            // If this line is blank or has a code block, default to 1 space after marker
            content_column = column_after_marker + 1;
        }

        Some(ListData { list_block, content_column })
    }

    fn parse_list_marker(
        arena: &'a Arena<'a>,
        line: &'a str,
        index: usize,
    ) -> Option<ListMarkerData<'a>> {
        match line.as_bytes()[index] {
            // spec: A bullet list marker is a -, +, or * character.
            b'-' | b'+' | b'*' => {
                if Self::is_space_tab_or_end(line, index + 1) {
                    let bullet_list = BulletList::default();
                    bullet_list.set_marker(Some(&line[index..=index]));
                    Some(ListMarkerData {
                        list_block: arena.alloc(bullet_list),
                        index_after_marker: index + 1,
                    })
                } else {
                    None
                }
            }
            _ => Self::parse_ordered_list(arena, line, index),
        }
    }

    // spec: An ordered list marker is a sequence of 1-9 arabic digits (0-9), followed by either a `.` character or a
    // `)` character.
    fn parse_ordered_list(
        arena: &'a Arena<'a>,
        line: &'a str,
        index: usize,
    ) -> Option<ListMarkerData<'a>> {
        let mut digits = 0;
        for (i, b) in line.bytes().enumerate().skip(index) {
            match b {
                b'0'..=b'9' => {
                    digits += 1;
                    if digits > 9 {
                        return None;
                    }
                }
                b'.' | b')' => {
                    if digits >= 1 && Self::is_space_tab_or_end(line, i + 1) {
                        let number = &line[index..i];
                        let ordered_list = OrderedList::default();
                        ordered_list.set_marker_start_number(number.parse().ok());
                        ordered_list.set_marker_delimiter(Some(&line[i..=i]));
                        return Some(ListMarkerData {
                            list_block: arena.alloc(ordered_list),
                            index_after_marker: i + 1,
                        });
                    }
                    return None;
                }
                _ => return None,
            }
        }
        None
    }

    fn is_space_tab_or_end(line: &str, index: usize) -> bool {
        matches!(line.as_bytes().get(index), None | Some(b' ' | b'\t'))
    }

    /// Returns true if the two list items are of the same type,
    /// with the same delimiter and bullet character. This is used
    /// in agglomerating list items into lists.
    fn lists_match(a: &Node<'a>, b: &Node<'a>) -> bool {
        match (a.data(), b.data()) {
            (NodeData::BulletList(a), NodeData::BulletList(b)) => a.get_marker() == b.get_marker(),
            (NodeData::OrderedList(a), NodeData::OrderedList(b)) => {
                a.get_marker_delimiter() == b.get_marker_delimiter()
            }
            _ => false,
        }
    }
}

pub struct Factory;

impl BlockParserFactory for Factory {
    fn try_start<'a>(
        &self,
        state: &dyn ParserState<'a>,
        matched_block_parser: &dyn MatchedBlockParser<'a>,
    ) -> Option<BlockStart<'a>> {
        let matched = matched_block_parser.get_matched_block_parser();

        if state.get_indent() >= Parsing::CODE_BLOCK_INDENT {
            return BlockStart::none();
        }
        let marker_index = state.get_next_non_space_index();
        let marker_column = state.get_column() + state.get_indent();
        // A paragraph that only has link reference definitions so far is still open
        let in_paragraph = matched.get_block().as_paragraph().is_some();
        let list_data = ListBlockParser::parse_list(
            state.arena(),
            state.get_line().get_content(),
            marker_index,
            marker_column,
            in_paragraph,
        )?;

        let new_column = list_data.content_column;
        let list_item_parser = Rc::new(ListItemParser::new(
            state.arena(),
            state.get_indent(),
            new_column - state.get_column(),
        ));

        // prepend the list block if needed
        if matched.as_list_block_parser().is_some_and(|matched| {
            ListBlockParser::lists_match(matched.block, list_data.list_block)
        }) {
            Some(BlockStart::of(vec![list_item_parser]).at_column(new_column))
        } else {
            let list_block_parser = Rc::new(ListBlockParser::new(list_data.list_block));
            // We start out with assuming a list is tight. If we find a blank line, we set it to loose later.
            list_block(list_data.list_block).set_tight(true);

            Some(BlockStart::of(vec![list_block_parser, list_item_parser]).at_column(new_column))
        }
    }
}

struct ListData<'a> {
    list_block: &'a Node<'a>,
    content_column: usize,
}

struct ListMarkerData<'a> {
    list_block: &'a Node<'a>,
    index_after_marker: usize,
}
