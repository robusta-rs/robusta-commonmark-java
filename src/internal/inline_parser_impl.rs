use std::{any::Any, borrow::Cow, cell::OnceCell, mem, ptr, sync::Arc};

use rustc_hash::FxHashMap;

use crate::{
    Arena,
    node::{HardLineBreak, Node, SoftLineBreak, SourceSpans, Text},
    parser::{
        InlineParser, InlineParserContext, SourceLines,
        beta::{
            InlineContentParser, InlineContentParserFactory, InlineParserState, LinkInfo,
            LinkProcessor, Position, Scanner,
        },
        delimiter::{DelimiterProcessor, DelimiterRun},
    },
    text::Characters,
};

use super::{
    bracket::Bracket,
    delimiter::Delimiter,
    inline::{
        asterisk_delimiter_processor::ASTERISK_DELIMITER_PROCESSOR, autolink_inline_parser,
        backslash_inline_parser, backticks_inline_parser, core_link_processor::CoreLinkProcessor,
        entity_inline_parser, html_inline_parser, link_result_impl::Type,
        underscore_delimiter_processor::UNDERSCORE_DELIMITER_PROCESSOR,
    },
    staggered_delimiter_processor::StaggeredDelimiterProcessor,
    util::{escaping::Escaping, link_scanner::LinkScanner},
};

pub struct InlineParserImpl<'c, 'a> {
    arena: &'a Arena<'a>,

    context: &'c dyn InlineParserContext<'a>,
    inline_content_parser_factories: Vec<&'c dyn InlineContentParserFactory>,
    delimiter_processors: FxHashMap<char, Arc<dyn DelimiterProcessor>>,
    link_processors: Vec<&'c dyn LinkProcessor>,
    special_characters: BitSet,
    link_markers: BitSet,
    max_inline_nesting: usize,

    /// Whether `max_inline_nesting` is in effect, i.e. whether nesting depth is tracked.
    limit_inline_nesting: bool,

    /// How deeply nested each inline node we created is, keyed by node identity. A node's depth is one more than the
    /// deepest recorded depth among the nodes it wraps, so it accounts for its whole subtree without having to walk it.
    /// Both emphasis-like delimiters and links/images record here and read from here, so neither can be used to hide
    /// depth from the other. Only maintained when `limit_inline_nesting` is set.
    nesting_depths: FxHashMap<*const Node<'a>, usize>,

    /// The parsers for the current snippet, each with its trigger characters
    inline_parsers: Vec<(&'c [char], Box<dyn InlineContentParser>)>,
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
    pub fn new(context: &'c dyn InlineParserContext<'a>) -> Self {
        let inline_content_parser_factories = Self::calculate_inline_content_parser_factories(
            context.get_custom_inline_content_parser_factories(),
        );
        let delimiter_processors =
            Self::calculate_delimiter_processors(context.get_custom_delimiter_processors());
        let link_markers = Self::calculate_link_markers(context.get_custom_link_markers());
        let max_inline_nesting = context.get_max_inline_nesting();
        Self {
            arena: context.arena(),
            context,
            special_characters: Self::calculate_special_characters(
                &link_markers,
                delimiter_processors.keys(),
                &inline_content_parser_factories,
            ),
            inline_content_parser_factories,
            delimiter_processors,
            link_processors: Self::calculate_link_processors(context.get_custom_link_processors()),
            link_markers,
            max_inline_nesting,
            limit_inline_nesting: max_inline_nesting != usize::MAX,
            nesting_depths: FxHashMap::default(),
            inline_parsers: Vec::new(),
            scanner: Scanner::of(SourceLines::empty()),
            include_source_spans: false,
            trailing_spaces: 0,
            last_delimiter: None,
            last_bracket: None,
        }
    }

    fn calculate_inline_content_parser_factories(
        custom_factories: &'c [Box<dyn InlineContentParserFactory>],
    ) -> Vec<&'c dyn InlineContentParserFactory> {
        // Custom parsers can override built-in parsers if they want, so make sure they are tried first
        let core_factories: [&dyn InlineContentParserFactory; 5] = [
            &backslash_inline_parser::Factory,
            &backticks_inline_parser::Factory,
            &entity_inline_parser::Factory,
            &autolink_inline_parser::Factory,
            &html_inline_parser::Factory,
        ];
        custom_factories.iter().map(|factory| &**factory).chain(core_factories).collect()
    }

    fn calculate_link_processors(
        link_processors: &'c [Box<dyn LinkProcessor>],
    ) -> Vec<&'c dyn LinkProcessor> {
        // Custom link processors can override the built-in behavior, so make sure they are tried first
        let core_processors: [&dyn LinkProcessor; 1] = [&CoreLinkProcessor];
        link_processors.iter().map(|processor| &**processor).chain(core_processors).collect()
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

    fn calculate_link_markers(link_markers: &[char]) -> BitSet {
        let mut bit_set = BitSet::default();
        for c in link_markers {
            bit_set.set(*c);
        }
        bit_set.set('!');
        bit_set
    }

    fn calculate_special_characters<'s, I: Iterator<Item = &'s char>>(
        link_markers: &BitSet,
        delimiter_characters: I,
        inline_content_parser_factories: &[&dyn InlineContentParserFactory],
    ) -> BitSet {
        let mut bit_set = link_markers.clone();
        for c in delimiter_characters {
            bit_set.set(*c);
        }
        for factory in inline_content_parser_factories {
            for c in factory.get_trigger_characters() {
                bit_set.set(*c);
            }
        }
        bit_set.set('[');
        bit_set.set(']');
        bit_set.set('!');
        bit_set.set('\n');
        bit_set
    }

    fn create_inline_content_parsers(&self) -> Vec<(&'c [char], Box<dyn InlineContentParser>)> {
        self.inline_content_parser_factories
            .iter()
            .map(|factory| (factory.get_trigger_characters(), factory.create()))
            .collect()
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
        self.nesting_depths.clear();
        self.inline_parsers = self.create_inline_content_parsers();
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
            ']' => return Some(vec![self.parse_close_bracket()]),
            '\n' => return Some(vec![self.parse_line_break()]),
            Scanner::END => return None,
            _ => {}
        }

        if self.link_markers.get(c) {
            let marker_position = self.scanner.position();
            if let Some(nodes) = self.parse_link_marker() {
                return Some(nodes);
            }
            // Reset and try other things (e.g. inline parsers below)
            self.scanner.set_position(marker_position);
        }

        // No inline parser, delimiter or other special handling.
        if !self.special_characters.get(c) {
            return Some(vec![self.parse_text()]);
        }

        let position = self.scanner.position();
        // Each parser gets this as its state, so the list can't stay borrowed
        let mut inline_parsers = mem::take(&mut self.inline_parsers);
        let parsed_inline = inline_parsers
            .iter_mut()
            .filter(|(trigger_characters, _)| trigger_characters.contains(&c))
            .find_map(|(_, inline_parser)| {
                let parsed_inline = inline_parser.try_parse(self);
                if parsed_inline.is_none() {
                    // Reset position
                    self.scanner.set_position(position);
                }
                parsed_inline
            });
        self.inline_parsers = inline_parsers;
        if let Some(parsed_inline) = parsed_inline {
            let parsed_inline_impl = parsed_inline.0;
            let node = parsed_inline_impl.get_node();
            self.scanner.set_position(parsed_inline_impl.get_position());
            if self.include_source_spans && node.get_source_spans().is_empty() {
                let source = self.scanner.get_source(position, self.scanner.position());
                node.set_source_spans(source.get_source_spans());
            }
            return Some(vec![node]);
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

    /// If next character is `[`, add a bracket to the stack.
    /// Otherwise, return `None`.
    fn parse_link_marker(&mut self) -> Option<Vec<&'a Node<'a>>> {
        let marker_position = self.scanner.position();
        self.scanner.next();
        let bracket_position = self.scanner.position();
        if self.scanner.next_char('[') {
            let content_position = self.scanner.position();
            let bang_node = self.text(&self.scanner.get_source(marker_position, bracket_position));
            let bracket_node =
                self.text(&self.scanner.get_source(bracket_position, content_position));

            // Add entry to stack for this opener
            self.add_bracket(Bracket::with_marker(
                bang_node,
                marker_position,
                bracket_node,
                bracket_position,
                content_position,
                self.last_bracket,
                self.last_delimiter,
            ));
            Some(vec![bang_node, bracket_node])
        } else {
            None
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
            // Matching opener, but it's not allowed, just return a literal.
            self.remove_last_bracket();
            return self.text(&self.scanner.get_source(before_close, after_close));
        }

        if let Some(link_or_image) = self.parse_link_or_image(opener, before_close) {
            return link_or_image;
        }
        self.scanner.set_position(after_close);

        // Nothing parsed, just parse the bracket as text and continue
        self.remove_last_bracket();
        self.text(&self.scanner.get_source(before_close, after_close))
    }

    fn parse_link_or_image(
        &mut self,
        opener: &'a Bracket<'a>,
        before_close: Position,
    ) -> Option<&'a Node<'a>> {
        let link_info = self.parse_link_info(opener, before_close)?;
        let processor_start_position = self.scanner.position();

        for link_processor in &self.link_processors {
            let link_result = link_processor.process(&link_info, &mut self.scanner, self.context);
            let Some(link_result) = link_result else {
                // Reset position in case the processor used the scanner, and it didn't work out.
                self.scanner.set_position(processor_start_position);
                continue;
            };

            let result = link_result.0;
            let node = result.get_node();
            let include_marker = result.is_include_marker();

            self.scanner.set_position(result.get_position());
            return match result.get_type() {
                Type::Wrap => self.wrap_bracket(opener, node, include_marker),
                Type::Replace => Some(self.replace_bracket(opener, node, include_marker)),
            };
        }

        None
    }

    fn parse_link_info(
        &mut self,
        opener: &Bracket<'a>,
        before_close: Position,
    ) -> Option<LinkInfoImpl<'a>> {
        // Check to see if we have a link (or image, with a ! in front). The different types:
        // - Inline:       `[foo](/uri)` or with optional title `[foo](/uri "title")`
        // - Reference links
        //   - Full:      `[foo][bar]` (foo is the text and bar is the label that needs to match a reference)
        //   - Collapsed: `[foo][]`    (foo is both the text and label)
        //   - Shortcut:  `[foo]`      (foo is both the text and label)

        // Starting position is after the closing `]`
        let after_close = self.scanner.position();

        // Maybe an inline link/image
        let destination_title = Self::parse_inline_destination_title(self.arena, &mut self.scanner);
        if let Some(destination_title) = destination_title {
            return Some(LinkInfoImpl {
                marker: opener.marker_node,
                opening_bracket: opener.bracket_node,
                text_start: opener.content_position,
                text_end: before_close,
                text: OnceCell::new(),
                label: None,
                destination: Some(destination_title.destination),
                title: destination_title.title,
                after_text_bracket: after_close,
            });
        }
        // Not an inline link/image, rewind back to after `]`.
        self.scanner.set_position(after_close);

        // Maybe a reference link/image like `[foo][bar]`, `[foo][]` or `[foo]`.
        // Note that even `[foo](` could be a valid link if foo is a reference, which is why we try this even if the `(`
        // failed to be parsed as an inline link/image before.

        // See if there's a link label like `[bar]` or `[]`
        let label = Self::parse_link_label(&mut self.scanner);
        if label.is_none() {
            // No label, rewind back
            self.scanner.set_position(after_close);
        }
        let text_is_reference = label.as_ref().is_none_or(|label| label.is_empty());
        if opener.bracket_after.get() && text_is_reference && opener.marker_node.is_none() {
            // In case of shortcut or collapsed links, the text is used as the reference. But the reference is not allowed to
            // contain an unescaped bracket, so if that's the case we don't need to continue. This is an optimization.
            return None;
        }

        Some(LinkInfoImpl {
            marker: opener.marker_node,
            opening_bracket: opener.bracket_node,
            text_start: opener.content_position,
            text_end: before_close,
            text: OnceCell::new(),
            label,
            destination: None,
            title: None,
            after_text_bracket: after_close,
        })
    }

    fn wrap_bracket(
        &mut self,
        opener: &Bracket<'a>,
        wrapper_node: &'a Node<'a>,
        include_marker: bool,
    ) -> Option<&'a Node<'a>> {
        // Wrapping this content would nest it one level deeper. Images can contain images, so without a limit input like
        // `![` n times, `x`, and `](u)` n times nests arbitrarily deep, same as for delimiters. Bail out before changing
        // anything; the caller then treats the brackets as plain text.
        //
        // Note that this can under-count by whatever nesting the process_delimiters call below adds to the content
        // afterwards (e.g. `[*a*](u)` with a limit of 1 still wraps, resulting in depth 2). That's bounded: the depth
        // recorded at the end of this method is exact by then, so anything wrapping the result sees the true depth, and
        // the tree can exceed the limit by at most one level.
        if self.limit_inline_nesting
            && opener.content_nesting_depth.get() >= self.max_inline_nesting
        {
            return None;
        }

        // Add all nodes between the opening bracket and now (closing bracket) as child nodes of the link
        let mut n = opener.bracket_node.get_next();
        while let Some(node) = n {
            let next = node.get_next();
            wrapper_node.append_child(node);
            n = next;
        }

        if self.include_source_spans {
            let marker_position = opener.marker_position.filter(|_| include_marker);
            let start_position = marker_position.unwrap_or(opener.bracket_position);
            let source = self.scanner.get_source(start_position, self.scanner.position());
            wrapper_node.set_source_spans(source.get_source_spans());
        }

        // Process delimiters such as emphasis inside link/image
        self.process_delimiters(opener.previous_delimiter);
        self.merge_child_text_nodes(wrapper_node);
        // We don't need the corresponding text node anymore, we turned it into a link/image node
        if let Some(marker_node) = opener.marker_node.filter(|_| include_marker) {
            marker_node.unlink();
        }
        opener.bracket_node.unlink();
        self.remove_last_bracket();

        // Record the depth after removing the bracket, so that it counts towards the content of the enclosing bracket (if
        // any) instead of this one. Note that process_delimiters above may have nested the content further, which
        // content_nesting_depth includes by now.
        self.record_nesting_depth(wrapper_node, opener.content_nesting_depth.get() + 1);

        // Links within links are not allowed. We found this link, so there can be no other links around it.
        if opener.marker_node.is_none() {
            self.disallow_previous_links();
        }

        Some(wrapper_node)
    }

    fn replace_bracket(
        &mut self,
        opener: &Bracket<'a>,
        node: &'a Node<'a>,
        include_marker: bool,
    ) -> &'a Node<'a> {
        // Remove delimiters (but keep text nodes)
        while let Some(last_delimiter) = self.last_delimiter
            && self.last_delimiter != opener.previous_delimiter
        {
            self.remove_delimiter_keep_node(last_delimiter);
        }

        if self.include_source_spans {
            let marker_position = opener.marker_position.filter(|_| include_marker);
            let start_position = marker_position.unwrap_or(opener.bracket_position);
            let source = self.scanner.get_source(start_position, self.scanner.position());
            node.set_source_spans(source.get_source_spans());
        }

        self.remove_last_bracket();

        // Remove nodes that we added since the opener, because we're replacing them
        let marker_node = opener.marker_node.filter(|_| include_marker);
        let mut n = Some(marker_node.unwrap_or(opener.bracket_node));
        while let Some(node) = n {
            let next = node.get_next();
            node.unlink();
            n = next;
        }

        // Record the depth after removing the bracket, so that it counts towards the content of the enclosing bracket (if
        // any) instead of this one. The replacement node typically has no children (e.g. a footnote reference), but a
        // `LinkProcessor` is free to attach some, so measure them.
        self.record_nesting_depth(
            node,
            self.nesting_depth_of_siblings(node.get_first_child(), None) + 1,
        );

        // Links within links are not allowed. We found this link, so there can be no other links around it.
        // Note that this makes any syntax like `[foo]` behave the same as built-in links, which is probably a good
        // default (it works for footnotes). It might be useful for a `LinkProcessor` to be able to specify the
        // behavior; something we could add to `LinkResult` in the future if requested.
        if opener.marker_node.is_none() || !include_marker {
            self.disallow_previous_links();
        }

        node
    }

    fn add_bracket(&mut self, bracket: Bracket<'a>) {
        if let Some(last_bracket) = self.last_bracket {
            last_bracket.bracket_after.set(true);
        }
        self.last_bracket = Some(self.arena.alloc_bracket(bracket));
    }

    fn remove_last_bracket(&mut self) {
        let Some(bracket) = self.last_bracket else { return };
        self.last_bracket = bracket.previous;
        // Whatever was nested inside this bracket is now content of the enclosing bracket, either as the child nodes of
        // the link/image this bracket formed, or (if it didn't form one) as the nodes that were between the brackets.
        if let Some(last_bracket) = self.last_bracket
            && bracket.content_nesting_depth > last_bracket.content_nesting_depth
        {
            last_bracket.content_nesting_depth.set(bracket.content_nesting_depth.get());
        }
    }

    fn disallow_previous_links(&self) {
        let mut bracket = self.last_bracket;
        while let Some(current) = bracket {
            if current.marker_node.is_none() {
                // Disallow link opener. It will still get matched, but will not result in a link.
                current.allowed.set(false);
            }
            bracket = current.previous;
        }
    }

    /// Try to parse the destination and an optional title for an inline link/image.
    fn parse_inline_destination_title(
        arena: &'a Arena<'a>,
        scanner: &mut Scanner<'a>,
    ) -> Option<DestinationTitle<'a>> {
        if !scanner.next_char('(') {
            return None;
        }

        scanner.whitespace();
        let destination = Self::parse_link_destination(arena, scanner)?;

        let mut title = None;
        let whitespace = scanner.whitespace();
        // title needs a whitespace before
        if whitespace >= 1 {
            title = Self::parse_link_title(arena, scanner);
            scanner.whitespace();
        }
        if !scanner.next_char(')') {
            // Don't have a closing `)`, so it's not a destination and title.
            // Note that something like `[foo](` could still be valid later, `(` will just be text.
            return None;
        }
        Some(DestinationTitle { destination, title })
    }

    /// Attempt to parse link destination, returning the string or `None` if no match.
    fn parse_link_destination(arena: &'a Arena<'a>, scanner: &mut Scanner<'a>) -> Option<&'a str> {
        let delimiter = scanner.peek();
        let start = scanner.position();
        if !LinkScanner::scan_link_destination(scanner) {
            return None;
        }

        let raw_destination = scanner.get_source(start, scanner.position()).get_content();
        let raw_destination = arena.alloc_str(raw_destination);
        let dest = if delimiter == '<' {
            // chop off surrounding <..>:
            &raw_destination[1..raw_destination.len() - 1]
        } else {
            raw_destination
        };

        Some(arena.alloc_str(Escaping::unescape_string(dest)))
    }

    /// Attempt to parse link title (sans quotes), returning the string or `None` if no match.
    fn parse_link_title(arena: &'a Arena<'a>, scanner: &mut Scanner<'a>) -> Option<&'a str> {
        let start = scanner.position();
        if !LinkScanner::scan_link_title(scanner) {
            return None;
        }

        // chop off ', " or parens
        let raw_title =
            arena.alloc_str(scanner.get_source(start, scanner.position()).get_content());
        let title = &raw_title[1..raw_title.len() - 1];
        Some(arena.alloc_str(Escaping::unescape_string(title)))
    }

    /// Attempt to parse a link label, returning the label between the brackets or `None`.
    fn parse_link_label(scanner: &mut Scanner<'a>) -> Option<Cow<'a, str>> {
        if !scanner.next_char('[') {
            return None;
        }

        let start = scanner.position();
        if !LinkScanner::scan_link_label_content(scanner) {
            return None;
        }
        let end = scanner.position();

        if !scanner.next_char(']') {
            return None;
        }

        let content = scanner.get_source(start, end).get_content();
        // spec: A link label can have at most 999 characters inside the square brackets.
        if LinkScanner::is_label_too_long(&content) {
            return None;
        }

        Some(content)
    }

    fn parse_line_break(&mut self) -> &'a Node<'a> {
        self.scanner.next();

        let hard = self.trailing_spaces >= 2;
        self.trailing_spaces = 0;
        if hard { self.arena.alloc(HardLineBreak) } else { self.arena.alloc(SoftLineBreak) }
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
        // Keep track of the bottom of each kind of opener to have a lower bound on search
        let mut opener_bottoms: FxHashMap<DelimiterSearchKey, Option<&'a Delimiter<'a>>> =
            FxHashMap::default();

        // Some delimiter processors only consume part of a run per call (e.g. 2 characters for StrongEmphasis), so a run
        // can be matched over and over, each time nesting the node just created one level deeper inside a new one. Input
        // like `*` n times, `x`, and `*` n times therefore nests as deep as the input is long, which would overflow the
        // stack of any recursive consumer of the tree (e.g. a renderer).
        //
        // To limit that, a match is only allowed if the node it creates would be nested at most max_inline_nesting levels
        // deep, which is one more than the deepest of the nodes it wraps (see nesting_depths). Measuring the content this
        // way rather than tracking the delimiters themselves also covers nesting that builds up without any delimiter
        // being reused, e.g. `*a ` n times and ` b*` n times, where each level uses a different pair of runs.
        //
        // Delimiters that can't be matched are left as plain text by the cleanup at the end of this method.

        // find first closer above stackBottom:
        let mut closer = self.last_delimiter;
        while let Some(current) = closer
            && current.previous.get() != stack_bottom
        {
            closer = current.previous.get();
        }
        // move forward, looking for closers, and handling each
        while let Some(current) = closer {
            let delimiter_processor = self.delimiter_processors.get(&current.delimiter_char);
            let Some(delimiter_processor) = delimiter_processor.filter(|_| current.can_close())
            else {
                closer = current.next.get();
                continue;
            };

            let search_key = DelimiterSearchKey {
                delimiter_char: current.delimiter_char,
                // Also distinguish by length of run and whether closer can open.
                case_number: current.original_length() % 3 + if current.can_open() { 3 } else { 0 },
            };
            let opener_bottom = opener_bottoms.get(&search_key).copied().flatten();

            let opening_delimiter_char = delimiter_processor.get_opening_character();

            // Found delimiter closer. Now look back for first matching opener.
            let mut used_delims = 0;
            let mut found_opener = None;
            let mut match_depth = 0;
            let mut created_node = None;
            let mut opener = current.previous.get();
            // The depth of the content is monotonically non-decreasing as opener moves further back (the range it would
            // wrap only grows), so instead of rescanning that ever-growing range from scratch for every candidate --
            // which would make a single closer's search quadratic -- extend a running maximum, scanning each
            // newly-exposed segment once.
            let mut scan_boundary = current.get_closer();
            let mut content_depth = 0;
            while let Some(candidate) = opener
                && opener != stack_bottom
                && opener != opener_bottom
            {
                if self.limit_inline_nesting {
                    content_depth = content_depth.max(self.nesting_depth_of_siblings(
                        candidate.get_opener().get_next(),
                        Some(scan_boundary),
                    ));
                    scan_boundary = candidate.get_opener();
                    if content_depth >= self.max_inline_nesting {
                        // Because the depth only grows as we move further back, no opener can match anymore.
                        break;
                    }
                }

                if candidate.can_open() && candidate.delimiter_char == opening_delimiter_char {
                    used_delims = delimiter_processor.process(self.arena, candidate, current);
                    if used_delims > 0 {
                        found_opener = Some(candidate);
                        match_depth = content_depth + 1;
                        // The node process() just created is conventionally inserted right after the opener's innermost
                        // remaining character (all built-in and extension `DelimiterProcessor`s follow this); grab it
                        // now, before the character removal below unlinks that very character.
                        created_node = candidate.get_opener().get_next();
                        break;
                    }
                }
                opener = candidate.previous.get();
            }

            let Some(opener) = found_opener else {
                // Set lower bound for future searches for openers.
                opener_bottoms.insert(search_key, current.previous.get());
                if !current.can_open() {
                    // We can remove a closer that can't be an opener,
                    // once we've seen there's no matching opener:
                    self.remove_delimiter_keep_node(current);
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

            if let Some(created_node) = created_node {
                self.record_nesting_depth(created_node, match_depth);
            }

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

    /// Remember how deeply nested a node we just created is, so that anything wrapping it later sees the depth it
    /// contributes: an enclosing delimiter pair looks it up via [`Self::nesting_depth_of_siblings`] (it needs the depth
    /// of a range of nodes), an enclosing bracket via the running maximum on [`Bracket::content_nesting_depth`] (it needs
    /// the depth of all content since the bracket was opened, so it can avoid looking at the nodes at all).
    fn record_nesting_depth(&mut self, node: &'a Node<'a>, depth: usize) {
        if !self.limit_inline_nesting {
            return;
        }
        self.nesting_depths.insert(ptr::from_ref(node), depth);
        if let Some(last_bracket) = self.last_bracket
            && depth > last_bracket.content_nesting_depth.get()
        {
            last_bracket.content_nesting_depth.set(depth);
        }
    }

    /// The deepest recorded nesting depth among the siblings starting at `first`, up to (excluding) `end` (or to the last
    /// sibling if `end` is `None`). Only these direct siblings are inspected, not their descendants -- each recorded depth
    /// already accounts for its own subtree.
    fn nesting_depth_of_siblings(
        &self,
        first: Option<&'a Node<'a>>,
        end: Option<&'a Node<'a>>,
    ) -> usize {
        let mut depth = 0;
        let mut node = first;
        while let Some(current) = node
            && node != end
        {
            if let Some(node_depth) = self.nesting_depths.get(&ptr::from_ref(current)) {
                depth = depth.max(*node_depth);
            }
            node = current.get_next();
        }
        depth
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
        if node.get_first_child().is_none() {
            return;
        }

        // Merge adjacent text nodes among the children of `node` and, iteratively, of all its descendants. An explicit
        // stack is used rather than recursion so that deeply nested inline content (e.g. thousands of nested emphasis)
        // cannot overflow the call stack. Each parent's text runs are disjoint from its descendants', so the order in
        // which parents are processed does not affect the result.
        let mut parents = vec![node];
        while let Some(parent) = parents.pop() {
            self.merge_text_nodes_inclusive(parent, &mut parents);
        }
    }

    fn merge_text_nodes_inclusive(&self, parent: &'a Node<'a>, parents: &mut Vec<&'a Node<'a>>) {
        let mut first = None;
        let mut last = None;
        let mut length = 0;

        let mut node = parent.get_first_child();
        let to_node = parent.get_last_child();
        while let Some(current) = node {
            if let Some(text) = current.as_text() {
                first = first.or(node);
                length += text.get_literal().len();
                last = node;
            } else {
                self.merge_if_needed(first.take(), last.take(), length);
                length = 0;

                // Defer this child's own children to the outer loop instead of recursing.
                if current.get_first_child().is_some() {
                    parents.push(current);
                }
            }
            if node == to_node {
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

#[derive(PartialEq, Eq, Hash)]
struct DelimiterSearchKey {
    delimiter_char: char,
    case_number: usize,
}

struct DelimiterData<'a> {
    characters: Vec<&'a Node<'a>>,
    can_close: bool,
    can_open: bool,
}

/// A destination and optional title for a link or image.
struct DestinationTitle<'a> {
    destination: &'a str,
    title: Option<&'a str>,
}

struct LinkInfoImpl<'a> {
    marker: Option<&'a Node<'a>>,
    opening_bracket: &'a Node<'a>,
    text_start: Position,
    text_end: Position,
    text: OnceCell<Cow<'a, str>>,
    label: Option<Cow<'a, str>>,
    destination: Option<&'a str>,
    title: Option<&'a str>,
    after_text_bracket: Position,
}

impl<'a> LinkInfo<'a> for LinkInfoImpl<'a> {
    fn marker(&self) -> Option<&'a Node<'a>> {
        self.marker
    }

    fn opening_bracket(&self) -> &'a Node<'a> {
        self.opening_bracket
    }

    fn text(&self, scanner: &Scanner<'a>) -> &str {
        // Inline links don't need the source text unless a custom processor requests it. Copying it eagerly for each
        // nested image would take quadratic time.
        self.text.get_or_init(|| scanner.get_source(self.text_start, self.text_end).get_content())
    }

    fn label(&self) -> Option<&str> {
        self.label.as_deref()
    }

    fn destination(&self) -> Option<&'a str> {
        self.destination
    }

    fn title(&self) -> Option<&'a str> {
        self.title
    }

    fn after_text_bracket(&self) -> Position {
        self.after_text_bracket
    }
}

/// The characters whose bit is set, as `java.util.BitSet`.
#[derive(Clone, Default)]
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
