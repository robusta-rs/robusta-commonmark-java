use crate::{
    Extension,
    parser::{self, ParserExtension},
};

use super::internal::{footnote_block_parser, footnote_link_processor::FootnoteLinkProcessor};

/// Extension for footnotes with syntax like GitHub Flavored Markdown:
///
/// ```markdown
/// Some text with a footnote[^1].
///
/// [^1]: The text of the footnote.
/// ```
///
/// The `[^1]` is a [`FootnoteReference`](super::FootnoteReference), with "1" being the label.
///
/// The line with `[^1]: ...` is a [`FootnoteDefinition`](super::FootnoteDefinition), with the contents as child nodes
/// (can be a paragraph like in the example, or other blocks like lists).
///
/// There is also optional support for inline footnotes, use [`Self::builder`] and then set
/// [`Builder::inline_footnotes`].
///
/// See [GitHub docs for footnotes](https://docs.github.com/en/get-started/writing-on-github/getting-started-with-writing-and-formatting-on-github/basic-writing-and-formatting-syntax#footnotes).
pub struct FootnotesExtension {
    inline_footnotes: bool,
}

impl FootnotesExtension {
    fn new(inline_footnotes: bool) -> Self {
        Self { inline_footnotes }
    }

    /// The extension with the default configuration (no support for inline footnotes).
    pub fn create() -> Self {
        Self::builder().build()
    }

    pub fn builder() -> Builder {
        Builder::default()
    }
}

impl Extension for FootnotesExtension {}

impl ParserExtension for FootnotesExtension {
    fn extend(&self, parser_builder: parser::Builder) -> parser::Builder {
        let parser_builder = parser_builder
            .custom_block_parser_factory(footnote_block_parser::Factory)
            .link_processor(FootnoteLinkProcessor);
        if self.inline_footnotes { parser_builder.link_marker('^') } else { parser_builder }
    }
}

/// Builder for configuring a [`FootnotesExtension`].
#[derive(Default)]
pub struct Builder {
    inline_footnotes: bool,
}

impl Builder {
    /// Enable support for inline footnotes without definitions, e.g.:
    ///
    /// ```markdown
    /// Some text^[this is an inline footnote]
    /// ```
    #[must_use]
    pub fn inline_footnotes(mut self, inline_footnotes: bool) -> Self {
        self.inline_footnotes = inline_footnotes;
        self
    }

    pub fn build(self) -> FootnotesExtension {
        FootnotesExtension::new(self.inline_footnotes)
    }
}
