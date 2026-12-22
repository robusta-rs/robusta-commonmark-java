use std::{any::Any, borrow::Cow, sync::Arc};

use rustc_hash::FxHashMap;

use crate::{
    Arena,
    node::{HardLineBreak, Image, Link, Node, SoftLineBreak, SourceSpans, Text},
    parser::{
        InlineParser, InlineParserContext, SourceLines,
        beta::Scanner,
        delimiter::{DelimiterProcessor, DelimiterRun},
    },
    text::Characters,
};

use super::{
    bracket::Bracket,
    delimiter::Delimiter,
    inline::{
        asterisk_delimiter_processor::ASTERISK_DELIMITER_PROCESSOR,
        autolink_inline_parser::AutolinkInlineParser,
        backslash_inline_parser::BackslashInlineParser,
        backticks_inline_parser::BackticksInlineParser, entity_inline_parser::EntityInlineParser,
        html_inline_parser::HtmlInlineParser, inline_content_parser::InlineContentParser,
        inline_parser_state::InlineParserState,
        underscore_delimiter_processor::UNDERSCORE_DELIMITER_PROCESSOR,
    },
    staggered_delimiter_processor::StaggeredDelimiterProcessor,
    util::{escaping::Escaping, link_scanner::LinkScanner},
};

type InlineContentParsers = &'static [&'static dyn InlineContentParser];

const INLINE_PARSERS: [(char, InlineContentParsers); 4] = [
    ('\\', &[&BackslashInlineParser]),
    ('`', &[&BackticksInlineParser]),
    ('&', &[&EntityInlineParser]),
    ('<', &[&AutolinkInlineParser, &HtmlInlineParser]),
];

pub struct InlineParserImpl<'c, 'a> {
    arena: &'a Arena<'a>,

    special_characters: BitSet,
    delimiter_processors: FxHashMap<char, Arc<dyn DelimiterProcessor>>,
    context: &'c dyn InlineParserContext<'a>,
    inline_parsers: FxHashMap<char, InlineContentParsers>,

    scanner: Scanner<'a>,
    include_source_spans: bool,
    trailing_spaces: usize,

    /// Top delimiter (emphasis, strong emphasis or custom emphasis). (Brackets are on a separate stack, different
    /// from the algorithm described in the spec.)
    last_delimiter: Option<&'a Delimiter<'a>>,

    /// Top opening bracket (`[` or `![)`).
    last_bracket: Option<&'a Bracket<'a>>,
}

impl<'c, 'a> InlineParserImpl<'c, 'a> {
    pub fn new(inline_parser_context: &'c dyn InlineParserContext<'a>) -> Self {
        let delimiter_processors = Self::calculate_delimiter_processors(
            inline_parser_context.get_custom_delimiter_processors(),
        );
        let inline_parsers = FxHashMap::from_iter(INLINE_PARSERS);
        Self {
            arena: inline_parser_context.arena(),
            special_characters: Self::calculate_special_characters(
                delimiter_processors.keys().chain(inline_parsers.keys()),
            ),
            delimiter_processors,
            context: inline_parser_context,
            inline_parsers,
            scanner: Scanner::of(SourceLines::empty()),
            include_source_spans: false,
            trailing_spaces: 0,
            last_delimiter: None,
            last_bracket: None,
        }
    }

    fn calculate_special_characters<'s, I: Iterator<Item = &'s char>>(characters: I) -> BitSet {
        let mut bit_set = BitSet::default();
        for c in characters {
            bit_set.set(*c);
        }
        bit_set.set('[');
        bit_set.set(']');
        bit_set.set('!');
        bit_set.set('\n');
        bit_set
    }

    fn calculate_delimiter_processors(
        delimiter_processors: &[Arc<dyn DelimiterProcessor>],
    ) -> FxHashMap<char, Arc<dyn DelimiterProcessor>> {
        let mut map = FxHashMap::default();
        Self::add_delimiter_processors(
            &[Arc::new(ASTERISK_DELIMITER_PROCESSOR), Arc::new(UNDERSCORE_DELIMITER_PROCESSOR)],
            &mut map,
        );
        Self::add_delimiter_processors(delimiter_processors, &mut map);
        map
    }

    fn add_delimiter_processors(
        delimiter_processors: &[Arc<dyn DelimiterProcessor>],
        map: &mut FxHashMap<char, Arc<dyn DelimiterProcessor>>,
    ) {
        for delimiter_processor in delimiter_processors {
            let opening = delimiter_processor.get_opening_character();
            let closing = delimiter_processor.get_closing_character();
            if opening == closing {
                let old = map.get_mut(&opening);
                if let Some(old) = old
                    && old.get_opening_character() == old.get_closing_character()
                {
                    // Only the map holds a staggered processor, so the others are never exclusive
                    let staggered = Arc::get_mut(old).and_then(|old| {
                        (old as &mut dyn Any).downcast_mut::<StaggeredDelimiterProcessor>()
                    });
                    if let Some(s) = staggered {
                        s.add(Arc::clone(delimiter_processor));
                    } else {
                        let mut s = StaggeredDelimiterProcessor::new(opening);
                        s.add(Arc::clone(old));
                        s.add(Arc::clone(delimiter_processor));
                        *old = Arc::new(s);
                    }
                } else {
                    Self::add_delimiter_processor_for_char(opening, delimiter_processor, map);
                }
            } else {
                Self::add_delimiter_processor_for_char(opening, delimiter_processor, map);
                Self::add_delimiter_processor_for_char(closing, delimiter_processor, map);
            }
        }
    }

    fn add_delimiter_processor_for_char(
        delimiter_char: char,
        to_add: &Arc<dyn DelimiterProcessor>,
        delimiter_processors: &mut FxHashMap<char, Arc<dyn DelimiterProcessor>>,
    ) {
        let existing = delimiter_processors.insert(delimiter_char, Arc::clone(to_add));
        assert!(
            existing.is_none(),
            "Delimiter processor conflict with delimiter char '{delimiter_char}'"
        );
    }
}

impl<'a> InlineParserState<'a> for InlineParserImpl<'_, 'a> {
    fn arena(&self) -> &'a Arena<'a> {
        self.arena
    }

    fn scanner(&mut self) -> &mut Scanner<'a> {
        &mut self.scanner
    }
}

impl<'a> InlineParser<'a> for InlineParserImpl<'_, 'a> {
    /// Parse content in block into inline children, appending them to the block node.
    fn parse(&mut self, lines: SourceLines<'a>, block: &'a Node<'a>) {
        self.reset(lines);

        while let Some(nodes) = self.parse_inline() {
            for node in nodes {
                block.append_child(node);
            }
        }

        self.process_delimiters(None);
        self.merge_child_text_nodes(block);
    }
}

impl<'a> InlineParserImpl<'_, 'a> {
    fn reset(&mut self, lines: SourceLines<'a>) {
        self.include_source_spans = !lines.get_source_spans().is_empty();
        self.scanner = Scanner::of(lines);
        self.trailing_spaces = 0;
        self.last_delimiter = None;
        self.last_bracket = None;
    }

    fn text(&self, source_lines: &SourceLines<'a>) -> &'a Node<'a> {
        let text = self.arena.alloc(Text::new(self.arena.alloc_str(source_lines.get_content())));
        text.set_source_spans(source_lines.get_source_spans());
        text
    }

    /// Parse the next inline element in subject, advancing our position.
    /// On success, return the new inline node.
    /// On failure, return `None`.
    fn parse_inline(&mut self) -> Option<Vec<&'a Node<'a>>> {
        let c = self.scanner.peek();

        match c {
            '[' => return Some(vec![self.parse_open_bracket()]),
            '!' => return Some(vec![self.parse_bang()]),
            ']' => return Some(vec![self.parse_close_bracket()]),
            '\n' => return Some(vec![self.parse_line_break()]),
            Scanner::END => return None,
            _ => {}
        }

        // No inline parser, delimiter or other special handling.
        if !self.special_characters.get(c) {
            return Some(vec![self.parse_text()]);
        }

        if let Some(inline_parsers) = self.inline_parsers.get(&c).copied() {
            let position = self.scanner.position();
            for inline_parser in inline_parsers {
                if let Some(parsed_inline) = inline_parser.try_parse(self) {
                    let parsed_inline_impl = parsed_inline.0;
                    let node = parsed_inline_impl.get_node();
                    self.scanner.set_position(parsed_inline_impl.get_position());
                    if self.include_source_spans && node.get_source_spans().is_empty() {
                        let source = self.scanner.get_source(position, self.scanner.position());
                        node.set_source_spans(source.get_source_spans());
                    }
                    return Some(vec![node]);
                }
                // Reset position
                self.scanner.set_position(position);
            }
        }

        if let Some(delimiter_processor) = self.delimiter_processors.get(&c).cloned()
            && let Some(nodes) = self.parse_delimiters(&*delimiter_processor, c)
        {
            return Some(nodes);
        }

        // If we get here, even for a special/delimiter character, we will just treat it as text.
        Some(vec![self.parse_text()])
    }

    /// Attempt to parse delimiters like emphasis, strong emphasis or custom delimiters.
    fn parse_delimiters(
        &mut self,
        delimiter_processor: &dyn DelimiterProcessor,
        delimiter_char: char,
    ) -> Option<Vec<&'a Node<'a>>> {
        let res = self.scan_delimiters(delimiter_processor, delimiter_char)?;

        let characters = res.characters;

        // Add entry to stack for this opener
        let delimiter = self.arena.alloc_delimiter(Delimiter::new(
            characters.clone(),
            delimiter_char,
            res.can_open,
            res.can_close,
            self.last_delimiter,
        ));
        self.last_delimiter = Some(delimiter);
        if let Some(previous) = delimiter.previous.get() {
            previous.next.set(Some(delimiter));
        }

        Some(characters)
    }

    /// Add open bracket to delimiter stack and add a text node to block's children.
    fn parse_open_bracket(&mut self) -> &'a Node<'a> {
        let start = self.scanner.position();
        self.scanner.next();
        let content_position = self.scanner.position();

        let node = self.text(&self.scanner.get_source(start, content_position));

        // Add entry to stack for this opener
        self.add_bracket(Bracket::link(
            node,
            start,
            content_position,
            self.last_bracket,
            self.last_delimiter,
        ));

        node
    }

    /// If next character is [, and ! delimiter to delimiter stack and add a text node to block's children.
    /// Otherwise just add a text node.
    fn parse_bang(&mut self) -> &'a Node<'a> {
        let start = self.scanner.position();
        self.scanner.next();
        if self.scanner.next_char('[') {
            let content_position = self.scanner.position();
            let node = self.text(&self.scanner.get_source(start, content_position));

            // Add entry to stack for this opener
            self.add_bracket(Bracket::image(
                node,
                start,
                content_position,
                self.last_bracket,
                self.last_delimiter,
            ));
            node
        } else {
            self.text(&self.scanner.get_source(start, self.scanner.position()))
        }
    }

    /// Try to match close bracket against an opening in the delimiter stack. Return either a link or image, or a
    /// plain [ character. If there is a matching delimiter, remove it from the delimiter stack.
    fn parse_close_bracket(&mut self) -> &'a Node<'a> {
        let before_close = self.scanner.position();
        self.scanner.next();
        let after_close = self.scanner.position();

        // Get previous `[` or `![`
        let Some(opener) = self.last_bracket else {
            // No matching opener, just return a literal.
            return self.text(&self.scanner.get_source(before_close, after_close));
        };

        if !opener.allowed.get() {
            // Matching opener but it's not allowed, just return a literal.
            self.remove_last_bracket();
            return self.text(&self.scanner.get_source(before_close, after_close));
        }

        // Check to see if we have a link/image

        let mut dest = None;
        let mut title = None;

        // Maybe a inline link like `[foo](/uri "title")`
        if self.scanner.next_char('(') {
            self.scanner.whitespace();
            dest = self.parse_link_destination();
            if dest.is_none() {
                self.scanner.set_position(after_close);
            } else {
                let whitespace = self.scanner.whitespace();
                // title needs a whitespace before
                if whitespace >= 1 {
                    title = self.parse_link_title();
                    self.scanner.whitespace();
                }
                if !self.scanner.next_char(')') {
                    // Don't have a closing `)`, so it's not a destination and title -> reset.
                    // Note that something like `[foo](` could be valid, `(` will just be text.
                    self.scanner.set_position(after_close);
                    dest = None;
                    title = None;
                }
            }
        }

        // Maybe a reference link like `[foo][bar]`, `[foo][]` or `[foo]`.
        // Note that even `[foo](` could be a valid link if there's a reference, which is why this is not just an `else`
        // here.
        if dest.is_none() {
            // See if there's a link label like `[bar]` or `[]`
            let mut r#ref = self.parse_link_label();
            if r#ref.is_none() {
                self.scanner.set_position(after_close);
            }
            if r#ref.as_ref().is_none_or(|r#ref| r#ref.is_empty()) && !opener.bracket_after.get() {
                // If the second label is empty `[foo][]` or missing `[foo]`, then the first label is the reference.
                // But it can only be a reference when there's no (unescaped) bracket in it.
                // If there is, we don't even need to try to look up the reference. This is an optimization.
                r#ref = Some(
                    self.scanner.get_source(opener.content_position, before_close).get_content(),
                );
            }

            if let Some(r#ref) = r#ref
                && let Some(definition) = self.context.get_link_reference_definition(&r#ref)
            {
                dest = Some(definition.get_destination());
                title = definition.get_title();
            }
        }

        if let Some(dest) = dest {
            // If we got here, we have a link or image
            let link_or_image = if opener.image {
                self.arena.alloc(Image::new(dest, title))
            } else {
                self.arena.alloc(Link::new(dest, title))
            };

            // Add all nodes between the opening bracket and now (closing bracket) as child nodes of the link
            let mut node = opener.node.get_next();
            while let Some(child) = node {
                let next = child.get_next();
                link_or_image.append_child(child);
                node = next;
            }

            if self.include_source_spans {
                let source =
                    self.scanner.get_source(opener.marker_position, self.scanner.position());
                link_or_image.set_source_spans(source.get_source_spans());
            }

            // Process delimiters such as emphasis inside link/image
            self.process_delimiters(opener.previous_delimiter);
            self.merge_child_text_nodes(link_or_image);
            // We don't need the corresponding text node anymore, we turned it into a link/image node
            opener.node.unlink();
            self.remove_last_bracket();

            // Links within links are not allowed. We found this link, so there can be no other link around it.
            if !opener.image {
                let mut bracket = self.last_bracket;
                while let Some(current) = bracket {
                    if !current.image {
                        // Disallow link opener. It will still get matched, but will not result in a link.
                        current.allowed.set(false);
                    }
                    bracket = current.previous;
                }
            }

            link_or_image
        } else {
            // No link or image, parse just the bracket as text and continue
            self.remove_last_bracket();

            self.scanner.set_position(after_close);
            self.text(&self.scanner.get_source(before_close, after_close))
        }
    }

    fn add_bracket(&mut self, bracket: Bracket<'a>) {
        if let Some(last_bracket) = self.last_bracket {
            last_bracket.bracket_after.set(true);
        }
        self.last_bracket = Some(self.arena.alloc_bracket(bracket));
    }

    fn remove_last_bracket(&mut self) {
        self.last_bracket = self.last_bracket.and_then(|last_bracket| last_bracket.previous);
    }

    /// Attempt to parse link destination, returning the string or `None` if no match.
    fn parse_link_destination(&mut self) -> Option<&'a str> {
        let delimiter = self.scanner.peek();
        let start = self.scanner.position();
        if !LinkScanner::scan_link_destination(&mut self.scanner) {
            return None;
        }

        let raw_destination = self.scanner.get_source(start, self.scanner.position()).get_content();
        let raw_destination = self.arena.alloc_str(raw_destination);
        let dest = if delimiter == '<' {
            // chop off surrounding <..>:
            &raw_destination[1..raw_destination.len() - 1]
        } else {
            raw_destination
        };

        Some(self.arena.alloc_str(Escaping::unescape_string(dest)))
    }

    /// Attempt to parse link title (sans quotes), returning the string or `None` if no match.
    fn parse_link_title(&mut self) -> Option<&'a str> {
        let start = self.scanner.position();
        if !LinkScanner::scan_link_title(&mut self.scanner) {
            return None;
        }

        // chop off ', " or parens
        let raw_title = self
            .arena
            .alloc_str(self.scanner.get_source(start, self.scanner.position()).get_content());
        let title = &raw_title[1..raw_title.len() - 1];
        Some(self.arena.alloc_str(Escaping::unescape_string(title)))
    }

    /// Attempt to parse a link label, returning the label between the brackets or `None`.
    fn parse_link_label(&mut self) -> Option<Cow<'a, str>> {
        if !self.scanner.next_char('[') {
            return None;
        }

        let start = self.scanner.position();
        if !LinkScanner::scan_link_label_content(&mut self.scanner) {
            return None;
        }
        let end = self.scanner.position();

        if !self.scanner.next_char(']') {
            return None;
        }

        let content = self.scanner.get_source(start, end).get_content();
        // spec: A link label can have at most 999 characters inside the square brackets.
        if LinkScanner::is_label_too_long(&content) {
            return None;
        }

        Some(content)
    }

    fn parse_line_break(&mut self) -> &'a Node<'a> {
        self.scanner.next();

        if self.trailing_spaces >= 2 {
            self.arena.alloc(HardLineBreak)
        } else {
            self.arena.alloc(SoftLineBreak)
        }
    }

    /// Parse the next character as plain text, and possibly more if the following characters are non-special.
    fn parse_text(&mut self) -> &'a Node<'a> {
        let start = self.scanner.position();
        self.scanner.next();
        let mut c;
        loop {
            c = self.scanner.peek();
            if c == Scanner::END || self.special_characters.get(c) {
                break;
            }
            self.scanner.next();
        }

        let source = self.scanner.get_source(start, self.scanner.position());
        let mut content = self.arena.alloc_str(source.get_content());

        if c == '\n' {
            // We parsed until the end of the line. Trim any trailing spaces and remember them (for hard line breaks).
            let end = Characters::skip_backwards(' ', content, content.len(), 0);
            self.trailing_spaces = content.len() - end;
            content = &content[..end];
        } else if c == Scanner::END {
            // For the last line, both tabs and spaces are trimmed for some reason (checked with commonmark.js).
            let end = Characters::skip_space_tab_backwards(content, content.len(), 0);
            content = &content[..end];
        }

        let text = self.arena.alloc(Text::new(content));
        text.set_source_spans(source.get_source_spans());
        text
    }

    /// Scan a sequence of characters with code delimiterChar, and return information about the number of delimiters
    /// and whether they are positioned such that they can open and/or close emphasis or strong emphasis.
    fn scan_delimiters(
        &mut self,
        delimiter_processor: &dyn DelimiterProcessor,
        delimiter_char: char,
    ) -> Option<DelimiterData<'a>> {
        let before = self.scanner.peek_previous_code_point();
        let start = self.scanner.position();

        // Quick check to see if we have enough delimiters.
        let delimiter_count = self.scanner.match_multiple(delimiter_char);
        if delimiter_count < delimiter_processor.get_min_length() {
            self.scanner.set_position(start);
            return None;
        }

        // We do have enough, extract a text node for each delimiter character.
        let mut delimiters = Vec::with_capacity(delimiter_count);
        self.scanner.set_position(start);
        let mut position_before = start;
        while self.scanner.next_char(delimiter_char) {
            delimiters.push(
                self.text(&self.scanner.get_source(position_before, self.scanner.position())),
            );
            position_before = self.scanner.position();
        }

        let after = self.scanner.peek_code_point();

        // We could be more lazy here, in most cases we don't need to do every match case.
        let before_is_punctuation =
            before == Scanner::END || Characters::is_punctuation_code_point(before);
        let before_is_whitespace =
            before == Scanner::END || Characters::is_whitespace_code_point(before);
        let after_is_punctuation =
            after == Scanner::END || Characters::is_punctuation_code_point(after);
        let after_is_whitespace =
            after == Scanner::END || Characters::is_whitespace_code_point(after);

        let left_flanking = !after_is_whitespace
            && (!after_is_punctuation || before_is_whitespace || before_is_punctuation);
        let right_flanking = !before_is_whitespace
            && (!before_is_punctuation || after_is_whitespace || after_is_punctuation);
        let (can_open, can_close) = if delimiter_char == '_' {
            (
                left_flanking && (!right_flanking || before_is_punctuation),
                right_flanking && (!left_flanking || after_is_punctuation),
            )
        } else {
            (
                left_flanking && delimiter_char == delimiter_processor.get_opening_character(),
                right_flanking && delimiter_char == delimiter_processor.get_closing_character(),
            )
        };

        Some(DelimiterData { characters: delimiters, can_open, can_close })
    }

    fn process_delimiters(&mut self, stack_bottom: Option<&'a Delimiter<'a>>) {
        let mut openers_bottom: FxHashMap<char, Option<&'a Delimiter<'a>>> = FxHashMap::default();

        // find first closer above stackBottom:
        let mut closer = self.last_delimiter;
        while let Some(current) = closer
            && current.previous.get() != stack_bottom
        {
            closer = current.previous.get();
        }
        // move forward, looking for closers, and handling each
        while let Some(current) = closer {
            let delimiter_char = current.delimiter_char;

            let delimiter_processor = self.delimiter_processors.get(&delimiter_char);
            let Some(delimiter_processor) = delimiter_processor.filter(|_| current.can_close())
            else {
                closer = current.next.get();
                continue;
            };

            let opening_delimiter_char = delimiter_processor.get_opening_character();

            // Found delimiter closer. Now look back for first matching opener.
            let mut used_delims = 0;
            let mut found_opener = None;
            let mut potential_opener_found = false;
            let opener_bottom = openers_bottom.get(&delimiter_char).copied().flatten();
            let mut opener = current.previous.get();
            while let Some(candidate) = opener
                && opener != stack_bottom
                && opener != opener_bottom
            {
                if candidate.can_open() && candidate.delimiter_char == opening_delimiter_char {
                    potential_opener_found = true;
                    used_delims = delimiter_processor.process(self.arena, candidate, current);
                    if used_delims > 0 {
                        found_opener = Some(candidate);
                        break;
                    }
                }
                opener = candidate.previous.get();
            }

            let Some(opener) = found_opener else {
                if !potential_opener_found {
                    // Set lower bound for future searches for openers.
                    // Only do this when we didn't even have a potential
                    // opener (one that matches the character and can open).
                    // If an opener was rejected because of the number of
                    // delimiters (e.g. because of the "multiple of 3" rule),
                    // we want to consider it next time because the number
                    // of delimiters can change as we continue processing.
                    openers_bottom.insert(delimiter_char, current.previous.get());
                    if !current.can_open() {
                        // We can remove a closer that can't be an opener,
                        // once we've seen there's no matching opener:
                        self.remove_delimiter_keep_node(current);
                    }
                }
                closer = current.next.get();
                continue;
            };

            // Remove number of used delimiters nodes.
            let opener_length = opener.length() - used_delims;
            for delimiter in opener.characters.borrow_mut().drain(opener_length..) {
                delimiter.unlink();
            }
            for delimiter in current.characters.borrow_mut().drain(..used_delims) {
                delimiter.unlink();
            }

            self.remove_delimiters_between(opener, current);

            // No delimiter characters left to process, so we can remove delimiter and the now empty node.
            if opener.length() == 0 {
                self.remove_delimiter_and_nodes(opener);
            }

            if current.length() == 0 {
                let next = current.next.get();
                self.remove_delimiter_and_nodes(current);
                closer = next;
            }
        }

        // remove all delimiters
        while let Some(last_delimiter) = self.last_delimiter
            && self.last_delimiter != stack_bottom
        {
            self.remove_delimiter_keep_node(last_delimiter);
        }
    }

    fn remove_delimiters_between(&mut self, opener: &'a Delimiter<'a>, closer: &'a Delimiter<'a>) {
        let mut delimiter = closer.previous.get();
        while let Some(current) = delimiter
            && current != opener
        {
            let previous_delimiter = current.previous.get();
            self.remove_delimiter_keep_node(current);
            delimiter = previous_delimiter;
        }
    }

    /// Remove the delimiter and the corresponding text node. For used delimiters, e.g. `*` in `*foo*`.
    fn remove_delimiter_and_nodes(&mut self, delim: &'a Delimiter<'a>) {
        self.remove_delimiter(delim);
    }

    /// Remove the delimiter but keep the corresponding node as text. For unused delimiters such as `_` in `foo_bar`.
    fn remove_delimiter_keep_node(&mut self, delim: &'a Delimiter<'a>) {
        self.remove_delimiter(delim);
    }

    fn remove_delimiter(&mut self, delim: &'a Delimiter<'a>) {
        if let Some(previous) = delim.previous.get() {
            previous.next.set(delim.next.get());
        }
        if let Some(next) = delim.next.get() {
            next.previous.set(delim.previous.get());
        } else {
            // top of stack
            self.last_delimiter = delim.previous.get();
        }
    }

    fn merge_child_text_nodes(&self, node: &'a Node<'a>) {
        // No children, no need for merging
        if let (Some(first_child), Some(last_child)) =
            (node.get_first_child(), node.get_last_child())
        {
            self.merge_text_nodes_inclusive(first_child, last_child);
        }
    }

    fn merge_text_nodes_inclusive(&self, from_node: &'a Node<'a>, to_node: &'a Node<'a>) {
        let mut first = None;
        let mut last = None;
        let mut length = 0;

        let mut node = Some(from_node);
        while let Some(current) = node {
            if let Some(text) = current.as_text() {
                first = first.or(node);
                length += text.get_literal().len();
                last = node;
            } else {
                self.merge_if_needed(first.take(), last.take(), length);
                length = 0;

                self.merge_child_text_nodes(current);
            }
            if current == to_node {
                break;
            }
            node = current.get_next();
        }

        self.merge_if_needed(first, last, length);
    }

    fn merge_if_needed(
        &self,
        first: Option<&'a Node<'a>>,
        last: Option<&'a Node<'a>>,
        text_length: usize,
    ) {
        if let (Some(first), Some(last)) = (first, last)
            && first != last
            && let Some(first_text) = first.as_text()
        {
            let mut sb = String::with_capacity(text_length);
            sb.push_str(first_text.get_literal());
            let mut source_spans = SourceSpans::empty();
            if self.include_source_spans {
                source_spans.add_all(&first.get_source_spans());
            }
            let mut node = first.get_next();
            let stop = last.get_next();
            while let Some(current) = node
                && node != stop
            {
                if let Some(text) = current.as_text() {
                    sb.push_str(text.get_literal());
                }
                if self.include_source_spans {
                    source_spans.add_all(&current.get_source_spans());
                }

                node = current.get_next();
                current.unlink();
            }
            first_text.set_literal(self.arena.alloc_str(sb));
            if self.include_source_spans {
                first.set_source_spans(source_spans.get_source_spans());
            }
        }
    }
}

struct DelimiterData<'a> {
    characters: Vec<&'a Node<'a>>,
    can_close: bool,
    can_open: bool,
}

/// The characters whose bit is set, as `java.util.BitSet`.
#[derive(Default)]
struct BitSet {
    words: Vec<u64>,
}

impl BitSet {
    fn set(&mut self, c: char) {
        let word = c as usize / 64;
        if word >= self.words.len() {
            self.words.resize(word + 1, 0);
        }
        self.words[word] |= 1 << (c as usize % 64);
    }

    fn get(&self, c: char) -> bool {
        self.words.get(c as usize / 64).is_some_and(|word| word & (1 << (c as usize % 64)) != 0)
    }
}
