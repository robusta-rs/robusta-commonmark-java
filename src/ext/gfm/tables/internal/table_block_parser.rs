use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use crate::{
    Arena,
    ext::gfm::tables::{Alignment, TableBlock, TableBody, TableCell, TableHead, TableRow},
    node::{Node, NodeData},
    parser::{
        InlineParser, SourceLine, SourceLines,
        block::{
            AbstractBlockParser, BlockContinue, BlockParserFactory, BlockStart, MatchedBlockParser,
            ParserState,
        },
    },
    text::Characters,
};

pub struct TableBlockParser<'a> {
    arena: &'a Arena<'a>,
    block: &'a Node<'a>,
    row_lines: RefCell<Vec<SourceLine<'a>>>,
    columns: Vec<TableCellInfo>,
    max_cells: Option<usize>,
    cells: Cell<usize>,
    can_have_lazy_continuation_lines: Cell<bool>,
}

impl<'a> TableBlockParser<'a> {
    fn new(
        arena: &'a Arena<'a>,
        columns: Vec<TableCellInfo>,
        header_line: SourceLine<'a>,
        max_cells: Option<usize>,
    ) -> Self {
        Self {
            arena,
            block: arena.alloc(NodeData::CustomBlock(Box::new(TableBlock))),
            row_lines: RefCell::new(vec![header_line]),
            columns,
            max_cells,
            cells: Cell::new(0),
            can_have_lazy_continuation_lines: Cell::new(true),
        }
    }
}

impl<'a> AbstractBlockParser<'a> for TableBlockParser<'a> {
    fn can_have_lazy_continuation_lines(&self) -> bool {
        self.can_have_lazy_continuation_lines.get()
    }

    fn get_block(&self) -> &'a Node<'a> {
        self.block
    }

    fn try_continue(&self, state: &dyn ParserState<'a>) -> Option<BlockContinue> {
        let content = state.get_line().get_content();
        let next_non_space = state.get_next_non_space_index();
        if let Some(pipe) = Characters::find('|', content, next_non_space) {
            // If we *only* have a pipe character (and whitespace), that is not a valid table row and ends the table.
            if pipe == next_non_space
                && Characters::skip_space_tab(content, pipe + 1, content.len()) == content.len()
            {
                // We also don't want the pipe to be added via lazy continuation.
                self.can_have_lazy_continuation_lines.set(false);
                return BlockContinue::none();
            }
            BlockContinue::at_index(state.get_index())
        } else {
            BlockContinue::none()
        }
    }

    fn add_line(&self, line: SourceLine<'a>) {
        self.row_lines.borrow_mut().push(line);
    }

    fn parse_inlines(&self, inline_parser: &mut dyn InlineParser<'a>) {
        let source_spans = self.block.get_source_spans();
        let row_lines = self.row_lines.borrow();

        let head = self.arena.alloc(NodeData::CustomNode(Box::new(TableHead)));
        if let Some(header_source_span) = source_spans.first() {
            head.add_source_span(*header_source_span);
        }
        self.block.append_child(head);

        let header_row = self.arena.alloc(NodeData::CustomNode(Box::new(TableRow)));
        header_row.set_source_spans(head.get_source_spans().to_vec());
        head.append_child(header_row);

        let header_cells = Self::split(self.arena, row_lines[0]);
        let header_columns = header_cells.len();
        for (i, cell) in header_cells.into_iter().enumerate() {
            header_row.append_child(self.parse_cell(cell, i, true, inline_parser));
        }

        let mut body = None;
        // Body starts at index 2. 0 is header, 1 is separator.
        for (row_index, row_line) in row_lines.iter().enumerate().skip(2) {
            let source_span = source_spans.get(row_index);
            let cells = Self::split(self.arena, *row_line);
            let row = self.arena.alloc(NodeData::CustomNode(Box::new(TableRow)));
            if let Some(source_span) = source_span {
                row.add_source_span(*source_span);
            }

            // Body can not have more columns than head
            for i in 0..header_columns {
                let cell = cells.get(i).copied().unwrap_or_else(|| SourceLine::of("", None));
                row.append_child(self.parse_cell(cell, i, false, inline_parser));
            }

            // It's valid to have a table without body. In that case, don't add an empty TableBody node.
            let body = *body.get_or_insert_with(|| {
                let body = self.arena.alloc(NodeData::CustomNode(Box::new(TableBody)));
                self.block.append_child(body);
                body
            });
            body.append_child(row);
            if let Some(source_span) = source_span {
                body.add_source_span(*source_span);
            }
        }
    }
}

impl<'a> TableBlockParser<'a> {
    fn parse_cell(
        &self,
        cell: SourceLine<'a>,
        column: usize,
        header: bool,
        inline_parser: &mut dyn InlineParser<'a>,
    ) -> &'a Node<'a> {
        if let Some(max_cells) = self.max_cells {
            assert!(
                self.cells.get() < max_cells,
                "Aborting parsing because maximum number of cells reached (max_cells = {max_cells})"
            );
            self.cells.update(|cells| cells + 1);
        }
        let table_cell = TableCell::default();
        table_cell.set_header(header);
        if let Some(cell_info) = self.columns.get(column) {
            table_cell.set_alignment(cell_info.alignment);
            table_cell.set_width(cell_info.width);
        }

        let table_cell = self.arena.alloc(NodeData::CustomNode(Box::new(table_cell)));
        if let Some(source_span) = cell.get_source_span() {
            table_cell.add_source_span(source_span);
        }

        let content = cell.get_content();
        let start = Characters::skip_space_tab(content, 0, content.len());
        let end = Characters::skip_space_tab_backwards(content, content.len(), start);
        inline_parser.parse(SourceLines::of(cell.substring(start, end)), table_cell);

        table_cell
    }

    fn split(arena: &'a Arena<'a>, line: SourceLine<'a>) -> Vec<SourceLine<'a>> {
        let row = line.get_content();
        let bytes = row.as_bytes();
        let non_space = Characters::skip_space_tab(row, 0, row.len());
        let mut cell_start = non_space;
        let mut cell_end = row.len();
        if bytes[non_space] == b'|' {
            // This row has leading/trailing pipes - skip the leading pipe
            cell_start = non_space + 1;
            // Strip whitespace from the end but not the pipe or we could miss an empty ("||") cell
            cell_end = Characters::skip_space_tab_backwards(row, row.len(), cell_start);
        }
        let mut cells = Vec::new();
        let mut i = cell_start;
        while i < cell_end {
            match bytes[i] {
                // Pipe is special for table parsing. An escaped pipe doesn't result in a new cell, but is
                // passed down to inline parsing as an unescaped pipe. Note that that applies even for the `\|`
                // in an input like `\\|` - in other words, table parsing doesn't support escaping backslashes.
                b'\\' if bytes[i + 1..cell_end].first() == Some(&b'|') => i += 1,
                b'|' => {
                    let content = Self::unescape_pipes(arena, &row[cell_start..i]);
                    let source_span = line.substring(cell_start, i).get_source_span();
                    cells.push(SourceLine::of(content, source_span));
                    // + 1 to skip the pipe itself for the next cell's span
                    cell_start = i + 1;
                }
                _ => {}
            }
            i += 1;
        }
        if cell_start < cell_end {
            let content = Self::unescape_pipes(arena, &row[cell_start..cell_end]);
            let source_span = line.substring(cell_start, row.len()).get_source_span();
            cells.push(SourceLine::of(content, source_span));
        }
        cells
    }

    /// The content of a cell, which Java's `split` collects in a `StringBuilder`: a slice of the row, copied only when it
    /// has an escaped pipe.
    fn unescape_pipes(arena: &'a Arena<'a>, cell: &'a str) -> &'a str {
        if cell.contains("\\|") { arena.alloc_str(cell.replace("\\|", "|")) } else { cell }
    }

    // Examples of valid separators:
    //
    // |-
    // -|
    // |-|
    // -|-
    // |-|-|
    // --- | ---
    fn parse_separator(s: &str) -> Option<Vec<TableCellInfo>> {
        let s = s.as_bytes();
        let mut columns = Vec::new();
        let mut pipes = 0;
        let mut valid = false;
        let mut i = 0;
        let mut width = 0;
        while let Some(c) = s.get(i) {
            match c {
                b'|' => {
                    i += 1;
                    pipes += 1;
                    if pipes > 1 {
                        // More than one adjacent pipe not allowed
                        return None;
                    }
                    // Need at least one pipe, even for a one column table
                    valid = true;
                }
                b'-' | b':' => {
                    if pipes == 0 && !columns.is_empty() {
                        // Need a pipe after the first column (first column doesn't need to start with one)
                        return None;
                    }
                    let mut left = false;
                    let mut right = false;
                    if *c == b':' {
                        left = true;
                        i += 1;
                        width += 1;
                    }
                    let mut have_dash = false;
                    while s.get(i) == Some(&b'-') {
                        i += 1;
                        width += 1;
                        have_dash = true;
                    }
                    if !have_dash {
                        // Need at least one dash
                        return None;
                    }
                    if s.get(i) == Some(&b':') {
                        right = true;
                        i += 1;
                        width += 1;
                    }
                    columns
                        .push(TableCellInfo { alignment: Self::get_alignment(left, right), width });
                    width = 0;
                    // Next, need another pipe
                    pipes = 0;
                }
                // White space is allowed between pipes and columns
                b' ' | b'\t' => i += 1,
                // Any other character is invalid
                _ => return None,
            }
        }
        valid.then_some(columns)
    }

    fn get_alignment(left: bool, right: bool) -> Option<Alignment> {
        match (left, right) {
            (true, true) => Some(Alignment::Center),
            (true, false) => Some(Alignment::Left),
            (false, true) => Some(Alignment::Right),
            (false, false) => None,
        }
    }
}

pub struct Factory {
    max_cells: Option<usize>,
}

impl Factory {
    pub fn new(max_cells: Option<usize>) -> Self {
        Self { max_cells }
    }
}

impl BlockParserFactory for Factory {
    fn try_start<'a>(
        &self,
        state: &dyn ParserState<'a>,
        matched_block_parser: &dyn MatchedBlockParser<'a>,
    ) -> Option<BlockStart<'a>> {
        let paragraph_lines = matched_block_parser.get_paragraph_lines();
        if let [.., paragraph] = *paragraph_lines.get_lines()
            && Characters::find('|', paragraph.get_content(), 0).is_some()
        {
            let line = state.get_line();
            let separator_line = line.substring(state.get_index(), line.get_content().len());
            let columns = TableBlockParser::parse_separator(separator_line.get_content());
            if let Some(columns) = columns
                && !columns.is_empty()
            {
                let header_cells = TableBlockParser::split(state.arena(), paragraph);
                if columns.len() >= header_cells.len() {
                    let parser =
                        TableBlockParser::new(state.arena(), columns, paragraph, self.max_cells);
                    return Some(
                        BlockStart::of(vec![Rc::new(parser)])
                            .at_index(state.get_index())
                            .replace_paragraph_lines(1),
                    );
                }
            }
        }
        BlockStart::none()
    }
}

struct TableCellInfo {
    alignment: Option<Alignment>,
    width: usize,
}
