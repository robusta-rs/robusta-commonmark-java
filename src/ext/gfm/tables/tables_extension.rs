use crate::{
    Extension,
    parser::{Builder, ParserExtension},
};

use super::internal::table_block_parser::Factory;

/// Extension for GFM tables using "|" pipes (GitHub Flavored Markdown).
///
/// Create it with [`Self::create`] and then configure it on the builder ([`Builder::extensions`]):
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
pub struct TablesExtension(());

impl TablesExtension {
    pub fn create() -> Self {
        Self(())
    }
}

impl Extension for TablesExtension {}

impl ParserExtension for TablesExtension {
    fn extend(&self, parser_builder: Builder) -> Builder {
        parser_builder.custom_block_parser_factory(Factory)
    }
}
