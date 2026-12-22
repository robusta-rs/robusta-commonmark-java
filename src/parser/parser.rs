use std::{io, sync::Arc};

use crate::{
    Arena, Extension,
    internal::{
        document_parser::{BlockType, DocumentParser},
        inline_parser_context_impl::InlineParserContextImpl,
        inline_parser_impl::InlineParserImpl,
        link_reference_definitions::LinkReferenceDefinitions,
    },
    node::Node,
};

use super::{
    IncludeSourceSpans, InlineParser, InlineParserContext, InlineParserFactory, PostProcessor,
    block::BlockParserFactory, delimiter::DelimiterProcessor,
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
    delimiter_processors: Vec<Arc<dyn DelimiterProcessor>>,
    inline_parser_factory: Box<dyn InlineParserFactory>,
    post_processors: Vec<Box<dyn PostProcessor>>,
    include_source_spans: IncludeSourceSpans,
}

impl Parser {
    fn new(mut builder: Builder) -> Self {
        let inline_parser_factory = builder.get_inline_parser_factory();
        let parser = Self {
            block_parser_factories: DocumentParser::calculate_block_parser_factories(
                builder.block_parser_factories,
                &builder.enabled_block_types,
            ),
            delimiter_processors: builder.delimiter_processors,
            inline_parser_factory,
            post_processors: builder.post_processors,
            include_source_spans: builder.include_source_spans,
        };

        // Try to construct an inline parser. Invalid configuration might result in a panic, which we want to detect as
        // soon as possible.
        let arena = Arena::new();
        let definitions = LinkReferenceDefinitions::default();
        parser.inline_parser_factory.create(&InlineParserContextImpl::new(
            &arena,
            &parser.delimiter_processors,
            &definitions,
        ));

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
            &self.delimiter_processors,
            self.include_source_spans,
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
    delimiter_processors: Vec<Arc<dyn DelimiterProcessor>>,
    post_processors: Vec<Box<dyn PostProcessor>>,
    enabled_block_types: Vec<BlockType>,
    inline_parser_factory: Option<Box<dyn InlineParserFactory>>,
    include_source_spans: IncludeSourceSpans,
}

impl Default for Builder {
    fn default() -> Self {
        Self {
            block_parser_factories: Vec::new(),
            delimiter_processors: Vec::new(),
            post_processors: Vec::new(),
            enabled_block_types: DocumentParser::get_default_block_parser_types().to_vec(),
            inline_parser_factory: None,
            include_source_spans: IncludeSourceSpans::default(),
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

    /// Whether to calculate [`SourceSpan`](crate::node::SourceSpan) for [`Node`].
    ///
    /// By default, source spans are disabled.
    #[must_use]
    pub fn include_source_spans(mut self, include_source_spans: IncludeSourceSpans) -> Self {
        self.include_source_spans = include_source_spans;
        self
    }

    /// Adds a custom block parser factory.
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

    /// Adds a custom delimiter processor.
    ///
    /// Note that multiple delimiter processors with the same characters can be added, as long as they have a different
    /// minimum length. In that case, the processor with the shortest matching length is used. Adding more than one
    /// delimiter processor with the same character and minimum length is invalid.
    #[must_use]
    pub fn custom_delimiter_processor<P: DelimiterProcessor>(
        mut self,
        delimiter_processor: P,
    ) -> Self {
        self.delimiter_processors.push(Arc::new(delimiter_processor));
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
