use std::{io, sync::Arc};

use crate::{
    Arena, Extension,
    internal::{
        definitions::Definitions,
        document_parser::{BlockType, DocumentParser},
        inline_parser_context_impl::InlineParserContextImpl,
        inline_parser_impl::InlineParserImpl,
    },
    node::Node,
};

use super::{
    IncludeSourceSpans, InlineParser, InlineParserContext, InlineParserFactory, PostProcessor,
    beta::{InlineContentParserFactory, LinkProcessor},
    block::BlockParserFactory,
    delimiter::DelimiterProcessor,
};

/// Parses input text to a tree of nodes.
///
/// Start with the [`Parser::builder`] method, configure the parser and build it. Example:
///
/// ```
/// use robusta_commonmark_java::{Arena, parser::Parser};
///
/// let arena = Arena::new();
/// let parser = Parser::builder().build();
/// let document = parser.parse(&arena, "input text");
/// ```
pub struct Parser {
    block_parser_factories: Vec<Box<dyn BlockParserFactory>>,
    inline_content_parser_factories: Vec<Box<dyn InlineContentParserFactory>>,
    delimiter_processors: Vec<Arc<dyn DelimiterProcessor>>,
    link_processors: Vec<Box<dyn LinkProcessor>>,
    link_markers: Vec<char>,
    inline_parser_factory: Box<dyn InlineParserFactory>,
    post_processors: Vec<Box<dyn PostProcessor>>,
    include_source_spans: IncludeSourceSpans,
    max_open_block_parsers: usize,
    max_inline_nesting: usize,
}

impl Parser {
    fn new(mut builder: Builder) -> Self {
        let inline_parser_factory = builder.get_inline_parser_factory();
        let parser = Self {
            block_parser_factories: DocumentParser::calculate_block_parser_factories(
                builder.block_parser_factories,
                &builder.enabled_block_types,
            ),
            inline_parser_factory,
            post_processors: builder.post_processors,
            inline_content_parser_factories: builder.inline_content_parser_factories,
            delimiter_processors: builder.delimiter_processors,
            link_processors: builder.link_processors,
            link_markers: builder.link_markers,
            include_source_spans: builder.include_source_spans,
            max_open_block_parsers: builder.max_open_block_parsers,
            max_inline_nesting: builder.max_inline_nesting,
        };

        // Try to construct an inline parser. Invalid configuration might result in a panic, which we want to detect as
        // soon as possible.
        let arena = Arena::new();
        let definitions = Definitions::default();
        let context = InlineParserContextImpl::new(
            &arena,
            &parser.inline_content_parser_factories,
            &parser.delimiter_processors,
            &parser.link_processors,
            &parser.link_markers,
            parser.max_inline_nesting,
            &definitions,
        );
        parser.inline_parser_factory.create(&context);

        parser
    }

    /// Create a new builder for configuring a [`Parser`].
    pub fn builder() -> Builder {
        Builder::default()
    }

    /// Parse the specified input text into a tree of nodes, and return the root node.
    ///
    /// This method is thread-safe (a new parser state is used for each invocation).
    pub fn parse<'a>(&self, arena: &'a Arena<'a>, input: &'a str) -> &'a Node<'a> {
        let document_parser = self.create_document_parser(arena);
        let document = document_parser.parse(input);
        self.post_process(arena, document)
    }

    /// Parse the specified reader into a tree of nodes, and return the root node.
    ///
    /// Note that if you have a file with a byte order mark (BOM), you need to skip it before handing the reader to this
    /// library.
    ///
    /// This method is thread-safe (a new parser state is used for each invocation).
    ///
    /// # Errors
    ///
    /// When reading fails, or the input is not UTF-8.
    pub fn parse_reader<'a, R: io::Read>(
        &self,
        arena: &'a Arena<'a>,
        input: R,
    ) -> io::Result<&'a Node<'a>> {
        let document_parser = self.create_document_parser(arena);
        let document = document_parser.parse_reader(input)?;
        Ok(self.post_process(arena, document))
    }

    fn create_document_parser<'a, 'p>(&'p self, arena: &'a Arena<'a>) -> DocumentParser<'a, 'p> {
        DocumentParser::new(
            arena,
            &self.block_parser_factories,
            &*self.inline_parser_factory,
            &self.inline_content_parser_factories,
            &self.delimiter_processors,
            &self.link_processors,
            &self.link_markers,
            self.include_source_spans,
            self.max_open_block_parsers,
            self.max_inline_nesting,
        )
    }

    fn post_process<'a>(&self, arena: &'a Arena<'a>, document: &'a Node<'a>) -> &'a Node<'a> {
        self.post_processors
            .iter()
            .fold(document, |document, post_processor| post_processor.process(arena, document))
    }
}

/// Builder for configuring a [`Parser`].
pub struct Builder {
    block_parser_factories: Vec<Box<dyn BlockParserFactory>>,
    inline_content_parser_factories: Vec<Box<dyn InlineContentParserFactory>>,
    delimiter_processors: Vec<Arc<dyn DelimiterProcessor>>,
    link_processors: Vec<Box<dyn LinkProcessor>>,
    post_processors: Vec<Box<dyn PostProcessor>>,
    link_markers: Vec<char>,
    enabled_block_types: Vec<BlockType>,
    inline_parser_factory: Option<Box<dyn InlineParserFactory>>,
    include_source_spans: IncludeSourceSpans,
    max_open_block_parsers: usize,
    max_inline_nesting: usize,
}

impl Default for Builder {
    fn default() -> Self {
        Self {
            block_parser_factories: Vec::new(),
            inline_content_parser_factories: Vec::new(),
            delimiter_processors: Vec::new(),
            link_processors: Vec::new(),
            post_processors: Vec::new(),
            link_markers: Vec::new(),
            enabled_block_types: DocumentParser::get_default_block_parser_types().to_vec(),
            inline_parser_factory: None,
            include_source_spans: IncludeSourceSpans::default(),
            max_open_block_parsers: 100,
            max_inline_nesting: 100,
        }
    }
}

impl Builder {
    /// Returns the configured [`Parser`].
    ///
    /// # Panics
    ///
    /// If two custom delimiter processors conflict, see [`Self::custom_delimiter_processor`].
    pub fn build(self) -> Parser {
        Parser::new(self)
    }

    /// Uses the extensions on this parser.
    #[must_use]
    pub fn extensions<'e, I: IntoIterator<Item = &'e dyn ParserExtension>>(
        self,
        extensions: I,
    ) -> Self {
        extensions.into_iter().fold(self, |builder, extension| extension.extend(builder))
    }

    /// Describe the list of markdown features the parser will recognize and parse.
    ///
    /// By default, CommonMark will recognize and parse all of [`BlockType`]'s elements. To parse only a subset of them,
    /// pass a list of each feature's associated type. If this list is empty, the parser will not recognize any
    /// CommonMark core features.
    ///
    /// E.g., to only parse headings and lists:
    ///
    /// ```
    /// use robusta_commonmark_java::parser::{BlockType, Parser};
    ///
    /// Parser::builder().enabled_block_types([BlockType::Heading, BlockType::ListBlock]);
    /// ```
    #[must_use]
    pub fn enabled_block_types<I: IntoIterator<Item = BlockType>>(
        mut self,
        enabled_block_types: I,
    ) -> Self {
        self.enabled_block_types = enabled_block_types.into_iter().collect();
        self
    }

    /// Whether to calculate source positions for parsed [`Node`]s, see [`Node::get_source_spans`].
    ///
    /// By default, source spans are disabled.
    #[must_use]
    pub fn include_source_spans(mut self, include_source_spans: IncludeSourceSpans) -> Self {
        self.include_source_spans = include_source_spans;
        self
    }

    /// Limit how many block parsers may be open at once while parsing.
    ///
    /// Once the limit is reached, additional block starts are treated as plain text instead of creating deeper nested
    /// block structure. The document root parser is not counted.
    ///
    /// The default is 100; use [`usize::MAX`] for no limit.
    #[must_use]
    pub fn max_open_block_parsers(mut self, max_open_block_parsers: usize) -> Self {
        self.max_open_block_parsers = max_open_block_parsers;
        self
    }

    /// Limit how deeply inline nodes may nest inside each other while parsing, to protect against malicious input. This
    /// covers emphasis-like delimiters (e.g. `*` or the ins extension's `+`) as well as images, both of which can nest
    /// arbitrarily deep for a small amount of input:
    ///
    /// - Some delimiter processors only consume part of a run of delimiters at a time (e.g. two `*` characters for
    ///   [`StrongEmphasis`](crate::node::StrongEmphasis)), so a run of delimiters around a single character can nest one
    ///   level deeper for each pair that's consumed, as in `format!("{0}x{0}", "*".repeat(n))`.
    /// - Images can contain images, as in `format!("{}x{}", "![".repeat(n), "](u)".repeat(n))`.
    ///
    /// Once the limit is reached, the delimiters or brackets that would nest another level are treated as plain text
    /// instead. Note that the limit applies to the nesting of the resulting nodes, no matter which of the above (or which
    /// combination of them) produced it.
    ///
    /// Deeply nested inline nodes are a problem for any code that walks the resulting tree recursively, such as an
    /// [`AbstractVisitor`](crate::node::AbstractVisitor), which would otherwise overflow the stack.
    ///
    /// The default is 100; use [`usize::MAX`] for no limit.
    #[must_use]
    pub fn max_inline_nesting(mut self, max_inline_nesting: usize) -> Self {
        self.max_inline_nesting = max_inline_nesting;
        self
    }

    /// Add a custom block parser factory.
    ///
    /// Note that custom factories are applied *before* the built-in factories. This is so that extensions can change how
    /// some syntax is parsed that would otherwise be handled by built-in factories. "With great power comes great
    /// responsibility."
    #[must_use]
    pub fn custom_block_parser_factory<F: BlockParserFactory + 'static>(
        mut self,
        block_parser_factory: F,
    ) -> Self {
        self.block_parser_factories.push(Box::new(block_parser_factory));
        self
    }

    /// Add a factory for a custom inline content parser, for extending inline parsing or overriding built-in parsing.
    ///
    /// Note that parsers are triggered based on a special character as specified by
    /// [`InlineContentParserFactory::get_trigger_characters`]. It is possible to register multiple parsers for the same
    /// character, or even for some built-in special character such as `` ` ``. The custom parsers are tried first in
    /// order in which they are registered, and then the built-in ones.
    #[must_use]
    pub fn custom_inline_content_parser_factory<F: InlineContentParserFactory + 'static>(
        mut self,
        inline_content_parser_factory: F,
    ) -> Self {
        self.inline_content_parser_factories.push(Box::new(inline_content_parser_factory));
        self
    }

    /// Add a custom delimiter processor for inline parsing.
    ///
    /// Note that multiple delimiter processors with the same characters can be added, as long as they have a different
    /// minimum length. In that case, the processor with the shortest matching length is used. Adding more than one
    /// delimiter processor with the same character and minimum length is invalid.
    ///
    /// If you want more control over how parsing is done, you might want to use
    /// [`Self::custom_inline_content_parser_factory`] instead.
    #[must_use]
    pub fn custom_delimiter_processor<P: DelimiterProcessor>(
        mut self,
        delimiter_processor: P,
    ) -> Self {
        self.delimiter_processors.push(Arc::new(delimiter_processor));
        self
    }

    /// Add a custom link/image processor for inline parsing.
    ///
    /// Multiple link processors can be added, and will be tried in order in which they were added. If no link processor
    /// applies, the normal behavior applies. That means these can override built-in link parsing.
    #[must_use]
    pub fn link_processor<P: LinkProcessor + 'static>(mut self, link_processor: P) -> Self {
        self.link_processors.push(Box::new(link_processor));
        self
    }

    /// Add a custom link marker for link processing. A link marker is a character like `!` which, if it appears before
    /// the `[` of a link, changes the meaning of the link.
    ///
    /// If a link marker followed by a valid link is parsed, the [`LinkInfo`](super::beta::LinkInfo) that is passed to
    /// [`LinkProcessor`] will have its [`marker`](super::beta::LinkInfo::marker) set. A link processor should check the
    /// [`Text::get_literal`](crate::node::Text::get_literal) and then do any processing, and will probably want to use
    /// [`LinkResult::include_marker`](super::beta::LinkResult::include_marker).
    #[must_use]
    pub fn link_marker(mut self, link_marker: char) -> Self {
        self.link_markers.push(link_marker);
        self
    }

    #[must_use]
    pub fn post_processor<P: PostProcessor + 'static>(mut self, post_processor: P) -> Self {
        self.post_processors.push(Box::new(post_processor));
        self
    }

    /// Overrides the parser used for inline markdown processing.
    ///
    /// Provide an implementation of [`InlineParserFactory`] which provides a custom inline parser to modify how the
    /// following are parsed:
    ///
    /// - bold (`**`)
    /// - italic (`*`)
    /// - strikethrough (`~~`)
    /// - backtick quote (`` ` ``)
    /// - link (`[title](http://)`)
    /// - image (`![alt](http://)`)
    ///
    /// Note that if this method is not called, then the default implementation will be used.
    #[must_use]
    pub fn inline_parser_factory<F: InlineParserFactory + 'static>(
        mut self,
        inline_parser_factory: F,
    ) -> Self {
        self.inline_parser_factory = Some(Box::new(inline_parser_factory));
        self
    }

    fn get_inline_parser_factory(&mut self) -> Box<dyn InlineParserFactory> {
        self.inline_parser_factory.take().unwrap_or_else(|| Box::new(DefaultInlineParserFactory))
    }
}

struct DefaultInlineParserFactory;

impl InlineParserFactory for DefaultInlineParserFactory {
    fn create<'c, 'a: 'c>(
        &'c self,
        inline_parser_context: &'c dyn InlineParserContext<'a>,
    ) -> Box<dyn InlineParser<'a> + 'c> {
        Box::new(InlineParserImpl::new(inline_parser_context))
    }
}

/// Extension for [`Parser`].
pub trait ParserExtension: Extension {
    fn extend(&self, parser_builder: Builder) -> Builder;
}
