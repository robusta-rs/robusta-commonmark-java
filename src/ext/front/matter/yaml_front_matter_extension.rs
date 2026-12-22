use crate::{
    Extension,
    parser::{Builder, ParserExtension},
};

use super::internal::yaml_front_matter_block_parser::Factory;

/// Extension for YAML-like metadata.
///
/// Create it with [`Self::create`] and then configure it on the parser builder ([`Builder::extensions`]).
///
/// The parsed metadata is turned into [`YamlFrontMatterNode`](super::YamlFrontMatterNode). You can access the metadata
/// using [`YamlFrontMatterVisitor`](super::YamlFrontMatterVisitor).
pub struct YamlFrontMatterExtension(());

impl Extension for YamlFrontMatterExtension {}

impl ParserExtension for YamlFrontMatterExtension {
    fn extend(&self, parser_builder: Builder) -> Builder {
        parser_builder.custom_block_parser_factory(Factory)
    }
}

impl YamlFrontMatterExtension {
    pub fn create() -> Self {
        Self(())
    }
}
