use std::{
    cell::{Ref, RefCell},
    io, iter,
    rc::Rc,
    sync::Arc,
};

use crate::{
    Arena,
    node::{Node, SourceSpan},
    parser::{
        IncludeSourceSpans, InlineParserFactory, SourceLine, SourceLines,
        beta::{InlineContentParserFactory, LinkProcessor},
        block::{BlockParser, BlockParserFactory, MatchedBlockParser, ParserState},
        delimiter::DelimiterProcessor,
    },
    text::Characters,
};

use super::{
    block_quote_parser,
    block_start_impl::BlockStartImpl,
    definitions::Definitions,
    document_block_parser::DocumentBlockParser,
    fenced_code_block_parser, heading_parser, html_block_parser, indented_code_block_parser,
    inline_parser_context_impl::InlineParserContextImpl,
    list_block_parser,
    paragraph_parser::ParagraphParser,
    thematic_break_parser,
    util::{line_reader::LineReader, parsing::Parsing},
};

/// A core block that the parser recognizes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlockType {
    /// [`BlockQuote`](crate::node::BlockQuote) (`>`)
    BlockQuote,
    /// [`Heading`](crate::node::Heading) (`#`)
    Heading,
    /// [`FencedCodeBlock`](crate::node::FencedCodeBlock) (```` ``` ````)
    FencedCodeBlock,
    /// [`HtmlBlock`](crate::node::HtmlBlock) (`<html></html>`)
    HtmlBlock,
    /// [`ThematicBreak`](crate::node::ThematicBreak) (Horizontal Rule) (`---`)
    ThematicBreak,
    /// [`ListBlock`](crate::node::ListBlock) (Ordered / Unordered List) (`1. / *`)
    ListBlock,
    /// [`IndentedCodeBlock`](crate::node::IndentedCodeBlock)
    IndentedCodeBlock,
}

const CORE_FACTORY_TYPES: [BlockType; 7] = [
    BlockType::BlockQuote,
    BlockType::Heading,
    BlockType::FencedCodeBlock,
    BlockType::HtmlBlock,
    BlockType::ThematicBreak,
    BlockType::ListBlock,
    BlockType::IndentedCodeBlock,
];

fn core_factory(block_type: BlockType) -> Box<dyn BlockParserFactory> {
    match block_type {
        BlockType::BlockQuote => Box::new(block_quote_parser::Factory),
        BlockType::Heading => Box::new(heading_parser::Factory),
        BlockType::FencedCodeBlock => Box::new(fenced_code_block_parser::Factory),
        BlockType::HtmlBlock => Box::new(html_block_parser::Factory),
        BlockType::ThematicBreak => Box::new(thematic_break_parser::Factory),
        BlockType::ListBlock => Box::new(list_block_parser::Factory),
        BlockType::IndentedCodeBlock => Box::new(indented_code_block_parser::Factory),
    }
}

/// How much longer the replacement of a `\0` is than the `\0`. In Java, they are equally long.
const NULL_GROWTH: usize = '\u{FFFD}'.len_utf8() - '\0'.len_utf8();

pub struct DocumentParser<'a, 'p> {
    arena: &'a Arena<'a>,

    line: SourceLine<'a>,

    /// Line index (0-based), or `usize::MAX` before the first line
    line_index: usize,

    /// current index (offset) in input line (0-based)
    index: usize,

    /// current column of input line (tab causes column to go to next 4-space tab stop) (0-based)
    column: usize,

    /// if the current column is within a tab character (partially consumed tab)
    column_is_in_tab: bool,

    next_non_space: usize,
    next_non_space_column: usize,
    indent: usize,
    blank: bool,

    block_parser_factories: &'p [Box<dyn BlockParserFactory>],
    inline_parser_factory: &'p dyn InlineParserFactory,
    inline_content_parser_factories: &'p [Box<dyn InlineContentParserFactory>],
    delimiter_processors: &'p [Arc<dyn DelimiterProcessor>],
    link_processors: &'p [Box<dyn LinkProcessor>],
    link_markers: &'p [char],
    include_source_spans: IncludeSourceSpans,
    max_open_block_parsers: usize,
    max_inline_nesting: usize,
    document_block_parser: Rc<DocumentBlockParser<'a>>,
    definitions: Definitions<'a>,

    open_block_parsers: Vec<OpenBlockParser<'a>>,
    all_block_parsers: Vec<Rc<dyn BlockParser<'a> + 'a>>,

    /// Line and column of each `\u{FFFD}` that replaces a `\0`
    replaced_nulls: Vec<(usize, usize)>,
}

impl<'a, 'p> DocumentParser<'a, 'p> {
    #[expect(clippy::too_many_arguments)]
    pub fn new(
        arena: &'a Arena<'a>,
        block_parser_factories: &'p [Box<dyn BlockParserFactory>],
        inline_parser_factory: &'p dyn InlineParserFactory,
        inline_content_parser_factories: &'p [Box<dyn InlineContentParserFactory>],
        delimiter_processors: &'p [Arc<dyn DelimiterProcessor>],
        link_processors: &'p [Box<dyn LinkProcessor>],
        link_markers: &'p [char],
        include_source_spans: IncludeSourceSpans,
        max_open_block_parsers: usize,
        max_inline_nesting: usize,
    ) -> Self {
        let document_block_parser = Rc::new(DocumentBlockParser::new(arena));
        let mut parser = Self {
            arena,
            line: SourceLine::of("", None),
            line_index: usize::MAX,
            index: 0,
            column: 0,
            column_is_in_tab: false,
            next_non_space: 0,
            next_non_space_column: 0,
            indent: 0,
            blank: false,
            block_parser_factories,
            inline_parser_factory,
            inline_content_parser_factories,
            delimiter_processors,
            link_processors,
            link_markers,
            include_source_spans,
            max_open_block_parsers,
            max_inline_nesting,
            document_block_parser: Rc::clone(&document_block_parser),
            definitions: Definitions::default(),
            open_block_parsers: Vec::new(),
            all_block_parsers: Vec::new(),
            replaced_nulls: Vec::new(),
        };
        parser.activate_block_parser(OpenBlockParser::new(document_block_parser, 0));
        parser
    }

    pub fn get_default_block_parser_types() -> &'static [BlockType] {
        &CORE_FACTORY_TYPES
    }

    pub fn calculate_block_parser_factories(
        custom_block_parser_factories: Vec<Box<dyn BlockParserFactory>>,
        enabled_block_types: &[BlockType],
    ) -> Vec<Box<dyn BlockParserFactory>> {
        // By having the custom factories come first, extensions are able to change behavior of core syntax.
        let mut list = custom_block_parser_factories;
        list.extend(enabled_block_types.iter().map(|block_type| core_factory(*block_type)));
        list
    }

    /// The main parsing function. Returns a parsed document AST.
    pub fn parse(mut self, input: &'a str) -> &'a Node<'a> {
        let mut line_start = 0;
        while let Some(line_break) = Characters::find_line_break(input, line_start) {
            self.parse_line(&input[line_start..line_break], line_start);
            line_start = if input[line_break..].starts_with("\r\n") {
                line_break + 2
            } else {
                line_break + 1
            };
        }
        if line_start < input.len() {
            self.parse_line(&input[line_start..], line_start);
        }

        self.finalize_and_process()
    }

    pub fn parse_reader<R: io::Read>(mut self, input: R) -> io::Result<&'a Node<'a>> {
        let mut line_reader = LineReader::new(input);
        let mut input_index = 0;
        while let Some(line) = line_reader.read_line()? {
            let line = self.arena.alloc_str(line);
            self.parse_line(line, input_index);
            input_index += line.len();
            if let Some(eol) = line_reader.get_line_terminator() {
                input_index += eol.len();
            }
        }

        Ok(self.finalize_and_process())
    }

    /// Analyze a line of text and update the document appropriately. We parse markdown text by calling this on each
    /// line of input, then finalizing the document.
    fn parse_line(&mut self, ln: &'a str, input_index: usize) {
        self.set_line(ln, input_index);

        // For each containing block, try to parse the associated line start.
        // The document will always match, so we can skip the first block parser and start at 1 matches
        let mut matches = 1;
        for i in 1..self.open_block_parsers.len() {
            let block_parser = Rc::clone(&self.open_block_parsers[i].block_parser);
            self.find_next_non_space();

            let Some(result) = block_parser.try_continue(&*self) else {
                break;
            };
            let block_continue = result.0;
            self.open_block_parsers[i].source_index = self.index;
            if block_continue.is_finalize() {
                self.add_source_spans();
                self.close_block_parsers(self.open_block_parsers.len() - i);
                return;
            }
            if let Some(new_index) = block_continue.get_new_index() {
                self.set_new_index(new_index);
            } else if let Some(new_column) = block_continue.get_new_column() {
                self.set_new_column(new_column);
            }
            matches += 1;
        }

        let mut unmatched_blocks = self.open_block_parsers.len() - matches;
        let mut block_parser = Rc::clone(&self.open_block_parsers[matches - 1].block_parser);
        let mut started_new_block = false;

        let mut last_index = self.index;

        // Unless last matched container is a code block, try new container starts,
        // adding children to the last matched container:
        let mut try_block_starts =
            block_parser.get_block().as_paragraph().is_some() || block_parser.is_container();
        while try_block_starts {
            last_index = self.index;
            self.find_next_non_space();

            // this is a little performance optimization:
            if self.blank
                || (self.indent < Parsing::CODE_BLOCK_INDENT
                    && Characters::is_letter(self.line.get_content(), self.next_non_space))
            {
                self.set_new_index(self.next_non_space);
                break;
            }

            let Some(block_start) = self.find_block_start(&*block_parser) else {
                self.set_new_index(self.next_non_space);
                break;
            };

            started_new_block = true;
            let source_index = self.index;

            // We're starting a new block. If we have any previous blocks that need to be closed, we need to do it now.
            if unmatched_blocks > 0 {
                self.close_block_parsers(unmatched_blocks);
                unmatched_blocks = 0;
            }

            if let Some(new_index) = block_start.get_new_index() {
                self.set_new_index(new_index);
            } else if let Some(new_column) = block_start.get_new_column() {
                self.set_new_column(new_column);
            }

            let mut replaced_source_spans = None;
            if block_start.get_replace_paragraph_lines() >= 1
                || block_start.is_replace_active_block_parser()
            {
                let active_block_parser = Rc::clone(
                    &self.open_block_parsers[self.open_block_parsers.len() - 1].block_parser,
                );
                if let Some(paragraph_parser) = active_block_parser.as_paragraph_parser() {
                    let lines = if block_start.is_replace_active_block_parser() {
                        usize::MAX
                    } else {
                        block_start.get_replace_paragraph_lines()
                    };
                    replaced_source_spans =
                        Some(self.replace_paragraph_lines(lines, paragraph_parser));
                } else if block_start.is_replace_active_block_parser() {
                    replaced_source_spans = Some(
                        self.prepare_active_block_parser_for_replacement(&*active_block_parser),
                    );
                }
            }

            for new_block_parser in block_start.get_block_parsers() {
                self.add_child(OpenBlockParser::new(Rc::clone(&new_block_parser), source_index));
                if let Some(replaced_source_spans) = &replaced_source_spans {
                    new_block_parser.get_block().set_source_spans(replaced_source_spans.clone());
                }
                try_block_starts = new_block_parser.is_container();
                block_parser = new_block_parser;
            }
        }

        // What remains at the offset is a text line. Add the text to the
        // appropriate block.

        // First check for a lazy continuation line
        if !started_new_block
            && !self.blank
            && self.get_active_block_parser().can_have_lazy_continuation_lines()
        {
            if let Some(open_block_parser) = self.open_block_parsers.last_mut() {
                open_block_parser.source_index = last_index;
            }
            // lazy paragraph continuation
            self.add_line();
        } else {
            // finalize any blocks not matched
            if unmatched_blocks > 0 {
                self.close_block_parsers(unmatched_blocks);
            }

            if !block_parser.is_container() {
                self.add_line();
            } else if !self.blank {
                // create paragraph container for line
                let paragraph_parser = Rc::new(ParagraphParser::new(self.arena));
                self.add_child(OpenBlockParser::new(paragraph_parser, last_index));
                self.add_line();
            } else {
                // This can happen for a list item like this:
                // ```
                // *
                // list item
                // ```
                //
                // The first line does not start a paragraph yet, but we still want to record source positions.
                self.add_source_spans();
            }
        }
    }

    fn set_line(&mut self, ln: &'a str, input_index: usize) {
        self.line_index = self.line_index.wrapping_add(1);
        self.index = 0;
        self.column = 0;
        self.column_is_in_tab = false;

        // Until `restore_source_spans`, the spans are of the input with each `\0` already replaced
        let input_index = input_index + NULL_GROWTH * self.replaced_nulls.len();
        let line_content = self.prepare_line(ln);
        let source_span = (self.include_source_spans != IncludeSourceSpans::None)
            .then(|| SourceSpan::of(self.line_index, 0, input_index, line_content.len()));
        self.line = SourceLine::of(line_content, source_span);
    }

    fn find_next_non_space(&mut self) {
        let mut i = self.index;
        let mut cols = self.column;

        self.blank = true;
        for b in &self.line.get_content().as_bytes()[self.index..] {
            match b {
                b' ' => cols += 1,
                b'\t' => cols += Parsing::columns_to_next_tab_stop(cols),
                _ => {
                    self.blank = false;
                    break;
                }
            }
            i += 1;
        }

        self.next_non_space = i;
        self.next_non_space_column = cols;
        self.indent = self.next_non_space_column - self.column;
    }

    fn set_new_index(&mut self, new_index: usize) {
        if new_index == self.index {
            // Staying where we are, so keep a partially consumed tab (e.g. after ">\t") as it is
            return;
        }
        if new_index >= self.next_non_space {
            // We can start from here, no need to calculate tab stops again
            self.index = self.next_non_space;
            self.column = self.next_non_space_column;
        }
        let length = self.line.get_content().len();
        while self.index < new_index && self.index != length {
            self.advance();
        }
        // If we're going to an index as opposed to a column, we're never within a tab
        self.column_is_in_tab = false;
    }

    fn set_new_column(&mut self, new_column: usize) {
        if new_column >= self.next_non_space_column {
            // We can start from here, no need to calculate tab stops again
            self.index = self.next_non_space;
            self.column = self.next_non_space_column;
        }
        let length = self.line.get_content().len();
        while self.column < new_column && self.index != length {
            self.advance();
        }
        if self.column > new_column {
            // Last character was a tab and we overshot our target
            self.index -= 1;
            self.column = new_column;
            self.column_is_in_tab = true;
        } else {
            self.column_is_in_tab = false;
        }
    }

    fn advance(&mut self) {
        let Some(c) = self.line.get_content()[self.index..].chars().next() else {
            return;
        };
        self.index += c.len_utf8();
        if c == '\t' {
            self.column += Parsing::columns_to_next_tab_stop(self.column);
        } else {
            // Java counts UTF-16 code units
            self.column += c.len_utf16();
        }
    }

    /// Add line content to the active block parser. We assume it can accept lines -- that check should be done before
    /// calling this.
    fn add_line(&mut self) {
        let content = if self.column_is_in_tab {
            // Our column is in a partially consumed tab. Expand the remaining columns (to the next tab stop) to spaces.
            let after_tab = self.index + 1;
            let rest = &self.line.get_content()[after_tab..];
            let spaces = Parsing::columns_to_next_tab_stop(self.column);
            self.arena.alloc_str(format!("{:spaces$}{rest}", ""))
        } else {
            &self.line.get_content()[self.index..]
        };
        // Note that if we're in a partially-consumed tab the length of the source span and the content don't match.
        let source_span = self
            .line
            .get_source_span()
            .filter(|source_span| {
                self.include_source_spans == IncludeSourceSpans::BlocksAndInlines
                    && self.index < source_span.get_length()
            })
            .map(|source_span| source_span.sub_span(self.index));
        self.get_active_block_parser().add_line(SourceLine::of(content, source_span));
        self.add_source_spans();
    }

    fn add_source_spans(&self) {
        if let Some(source_span) = self.line.get_source_span() {
            // Don't add source spans for Document itself (it would get the whole source text), so start at 1, not 0
            for open_block_parser in &self.open_block_parsers[1..] {
                // In case of a lazy continuation line, the index is less than where the block parser would expect the
                // contents to start, so let's use whichever is smaller.
                let block_index = open_block_parser.source_index.min(self.index);
                let length = self.line.get_content().len() - block_index;
                if length != 0 {
                    open_block_parser
                        .block_parser
                        .add_source_span(source_span.sub_span(block_index));
                }
            }
        }
    }

    fn find_block_start(&self, block_parser: &dyn BlockParser<'a>) -> Option<BlockStartImpl<'a>> {
        if self.open_block_parsers.len() > self.max_open_block_parsers {
            return None;
        }
        let matched_block_parser = MatchedBlockParserImpl::new(block_parser);
        self.block_parser_factories
            .iter()
            .find_map(|block_parser_factory| {
                block_parser_factory.try_start(self, &matched_block_parser)
            })
            .map(|result| result.0)
    }

    /// Walk through a block & children recursively, parsing string content into inline content where appropriate.
    fn process_inlines(&self) {
        let context = InlineParserContextImpl::new(
            self.arena,
            self.inline_content_parser_factories,
            self.delimiter_processors,
            self.link_processors,
            self.link_markers,
            self.max_inline_nesting,
            &self.definitions,
        );
        let mut inline_parser = self.inline_parser_factory.create(&context);

        for block_parser in &self.all_block_parsers {
            block_parser.parse_inlines(&mut *inline_parser);
        }
    }

    /// Add block of type tag as a child of the tip. If the tip can't accept children, close and finalize it and try
    /// its parent, and so on until we find a block that can accept children.
    fn add_child(&mut self, open_block_parser: OpenBlockParser<'a>) {
        let block = open_block_parser.block_parser.get_block();
        while !self.get_active_block_parser().can_contain(block) {
            self.close_block_parsers(1);
        }

        self.get_active_block_parser().get_block().append_child(block);
        self.activate_block_parser(open_block_parser);
    }

    fn activate_block_parser(&mut self, open_block_parser: OpenBlockParser<'a>) {
        self.open_block_parsers.push(open_block_parser);
    }

    fn deactivate_block_parser(&mut self) -> OpenBlockParser<'a> {
        self.open_block_parsers.pop().expect("the document's block parser is open until the end")
    }

    fn replace_paragraph_lines(
        &mut self,
        lines: usize,
        paragraph_parser: &ParagraphParser<'a>,
    ) -> Vec<SourceSpan> {
        // Remove lines from paragraph as the new block is using them.
        // If all lines are used, this also unlinks the Paragraph block.
        let source_spans = paragraph_parser.remove_lines(lines);
        // Close the paragraph block parser, which will finalize it.
        self.close_block_parsers(1);
        source_spans
    }

    fn prepare_active_block_parser_for_replacement(
        &mut self,
        block_parser: &dyn BlockParser<'a>,
    ) -> Vec<SourceSpan> {
        // Note that we don't want to parse inlines here, as it's getting replaced.
        self.deactivate_block_parser();

        // Do this so that source positions are calculated, which we will carry over to the replacing block.
        block_parser.close_block();
        block_parser.get_block().unlink();
        block_parser.get_block().get_source_spans().to_vec()
    }

    fn finalize_and_process(mut self) -> &'a Node<'a> {
        self.close_block_parsers(self.open_block_parsers.len());
        self.process_inlines();
        let document = BlockParser::get_block(&*self.document_block_parser);
        if !self.replaced_nulls.is_empty() {
            self.restore_source_spans(document);
        }
        document
    }

    fn close_block_parsers(&mut self, count: usize) {
        for _ in 0..count {
            let block_parser = self.deactivate_block_parser().block_parser;
            self.finalize(&*block_parser);
            // Remember for inline parsing. Note that a lot of blocks don't need inline parsing. We could have a
            // separate interface (e.g. BlockParserWithInlines) so that we only have to remember those that actually
            // have inlines to parse.
            self.all_block_parsers.push(block_parser);
        }
    }

    /// Finalize a block. Close it and do any necessary postprocessing, e.g. setting the content of blocks and
    /// collecting link reference definitions from paragraphs.
    fn finalize(&mut self, block_parser: &dyn BlockParser<'a>) {
        self.add_definitions_from(block_parser);
        block_parser.close_block();
    }

    fn add_definitions_from(&mut self, block_parser: &dyn BlockParser<'a>) {
        for definition_map in block_parser.get_definitions() {
            self.definitions.add_definitions(definition_map);
        }
    }

    /// Prepares the input line replacing `\0`
    fn prepare_line(&mut self, line: &'a str) -> &'a str {
        // Avoid building a new string in the majority of cases (no \0)
        if !line.contains('\0') {
            return line;
        }

        for (i, (index, _)) in line.match_indices('\0').enumerate() {
            self.replaced_nulls.push((self.line_index, index + i * NULL_GROWTH));
        }
        self.arena.alloc_str(line.replace('\0', "\u{FFFD}"))
    }

    /// Makes the source spans count each replaced `\0` as the one byte it is in the input.
    fn restore_source_spans(&self, document: &'a Node<'a>) {
        // The list is in document order
        let nulls_before =
            |position: (usize, usize)| self.replaced_nulls.partition_point(|null| *null < position);
        let restore = |line_index: usize, column_index: usize| {
            let line_start = nulls_before((line_index, 0));
            let nulls = &self.replaced_nulls[line_start..nulls_before((line_index, column_index))];
            // In a table cell, a column after an escaped pipe is too small, so it can be inside a replacement
            let column_index = nulls
                .last()
                .map_or(column_index, |(_, null)| column_index.max(null + '\u{FFFD}'.len_utf8()));
            column_index - NULL_GROWTH * nulls.len()
        };

        // Not recursive, because the depth of nested blocks has no limit
        let mut next = Some(document);
        while let Some(node) = next {
            let mut source_spans = node.get_source_spans().to_vec();
            for source_span in &mut source_spans {
                let line_index = source_span.get_line_index();
                let column_index = source_span.get_column_index();
                let start = restore(line_index, column_index);
                let end = restore(line_index, column_index + source_span.get_length());
                let growth = NULL_GROWTH * nulls_before((line_index, 0)) + (column_index - start);
                // A span that an extension creates can have the input index 0 on any line
                let input_index = source_span.get_input_index().saturating_sub(growth);
                *source_span = SourceSpan::of(line_index, start, input_index, end - start);
            }
            node.set_source_spans(source_spans);

            next = node.get_first_child().or_else(|| {
                iter::successors(next, |node| node.get_parent()).find_map(Node::get_next)
            });
        }
    }
}

impl<'a> ParserState<'a> for DocumentParser<'a, '_> {
    fn arena(&self) -> &'a Arena<'a> {
        self.arena
    }

    fn get_line(&self) -> SourceLine<'a> {
        self.line
    }

    fn get_index(&self) -> usize {
        self.index
    }

    fn get_next_non_space_index(&self) -> usize {
        self.next_non_space
    }

    fn get_column(&self) -> usize {
        self.column
    }

    fn get_indent(&self) -> usize {
        self.indent
    }

    fn is_blank(&self) -> bool {
        self.blank
    }

    fn get_active_block_parser(&self) -> &dyn BlockParser<'a> {
        &*self.open_block_parsers[self.open_block_parsers.len() - 1].block_parser
    }
}

struct MatchedBlockParserImpl<'b, 'a> {
    matched_block_parser: &'b dyn BlockParser<'a>,
    /// What `get_paragraph_lines` borrows if the matched block is not a paragraph
    empty: RefCell<SourceLines<'a>>,
}

impl<'b, 'a> MatchedBlockParserImpl<'b, 'a> {
    fn new(matched_block_parser: &'b dyn BlockParser<'a>) -> Self {
        Self { matched_block_parser, empty: RefCell::default() }
    }
}

impl<'a> MatchedBlockParser<'a> for MatchedBlockParserImpl<'_, 'a> {
    fn get_matched_block_parser(&self) -> &dyn BlockParser<'a> {
        self.matched_block_parser
    }

    fn get_paragraph_lines(&self) -> Ref<'_, SourceLines<'a>> {
        match self.matched_block_parser.as_paragraph_parser() {
            Some(paragraph_parser) => paragraph_parser.get_paragraph_lines(),
            None => self.empty.borrow(),
        }
    }
}

struct OpenBlockParser<'a> {
    block_parser: Rc<dyn BlockParser<'a> + 'a>,
    source_index: usize,
}

impl<'a> OpenBlockParser<'a> {
    fn new(block_parser: Rc<dyn BlockParser<'a> + 'a>, source_index: usize) -> Self {
        Self { block_parser, source_index }
    }
}
