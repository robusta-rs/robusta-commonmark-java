use crate::{
    Extension,
    parser::{self, ParserExtension},
};

use super::internal::table_block_parser::Factory;

/// Extension for GFM tables using "|" pipes (GitHub Flavored Markdown).
///
/// Create it with [`Self::create`] and then configure it on the builder ([`parser::Builder::extensions`]):
///
/// ```
/// use robusta_commonmark_java::{ext::gfm::tables::TablesExtension, parser::Parser};
///
/// let parser = Parser::builder().extensions([&TablesExtension::create() as _]).build();
/// ```
///
/// The parsed tables are turned into [`TableBlock`](super::TableBlock) blocks.
///
/// See [Tables (extension) in GitHub Flavored Markdown Spec](https://github.github.com/gfm/#tables-extension-).
pub struct TablesExtension {
    max_cells: Option<usize>,
}

impl TablesExtension {
    /// The default limit for the maximum number of cells, see [`Builder::max_cells`].
    pub const DEFAULT_MAX_CELLS: usize = 1_000_000;

    fn new(builder: &Builder) -> Self {
        Self { max_cells: builder.max_cells }
    }

    pub fn create() -> Self {
        Self::builder().build()
    }

    /// Returns a builder to configure the behavior of the extension.
    pub fn builder() -> Builder {
        Builder { max_cells: Some(Self::DEFAULT_MAX_CELLS) }
    }
}

impl Extension for TablesExtension {}

impl ParserExtension for TablesExtension {
    fn extend(&self, parser_builder: parser::Builder) -> parser::Builder {
        parser_builder.custom_block_parser_factory(Factory::new(self.max_cells))
    }
}

/// Builder for configuring a [`TablesExtension`].
pub struct Builder {
    max_cells: Option<usize>,
}

impl Builder {
    /// Set the maximum number of cells that are parsed for a single table; if more cells are present in the source,
    /// parsing will panic. This is to guard against malicious input.
    ///
    /// The default is [`TablesExtension::DEFAULT_MAX_CELLS`]; use `None` for no limit.
    #[must_use]
    pub fn max_cells(mut self, max_cells: Option<usize>) -> Self {
        self.max_cells = max_cells;
        self
    }

    /// Returns a configured extension.
    pub fn build(self) -> TablesExtension {
        TablesExtension::new(&self)
    }
}
