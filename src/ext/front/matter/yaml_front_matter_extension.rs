use std::sync::Arc;

use crate::{
    Extension,
    parser::{Builder, ParserExtension},
};

use super::{
    internal::yaml_front_matter_block_parser::Factory,
    parser::{FrontMatterParserFactory, YamlSubsetParserFactory},
};

/// Extension for YAML-like metadata.
///
/// Create it with [`Self::create`] and then configure it on the parser builder ([`Builder::extensions`]).
///
/// By default, the extension parses the subset of YAML with a built-in
/// [`YamlSubsetParser`](super::parser::YamlSubsetParser). The parsed metadata is turned into
/// [`YamlFrontMatterNode`](super::YamlFrontMatterNode). You can access the metadata using
/// [`YamlFrontMatterVisitor::read_data`](super::YamlFrontMatterVisitor::read_data).
///
/// Alternatively, you can create the extension with
/// [`RawContentParserFactory`](super::parser::RawContentParserFactory). It turns the YAML front matter into a
/// [`YamlFrontMatterRawContent`](super::YamlFrontMatterRawContent) node, which stores the entire front matter as a
/// string. You can access the content with
/// [`YamlFrontMatterVisitor::read_raw_content`](super::YamlFrontMatterVisitor::read_raw_content) to process it with other
/// tools.
///
/// Implement the [`FrontMatterParser`](super::parser::FrontMatterParser) trait and the corresponding factory to parse the
/// front matter with a custom parser.
pub struct YamlFrontMatterExtension {
    front_matter_parser_factory: Arc<dyn FrontMatterParserFactory>,
}

impl YamlFrontMatterExtension {
    fn new(front_matter_parser_factory: Arc<dyn FrontMatterParserFactory>) -> Self {
        Self { front_matter_parser_factory }
    }
}

impl Extension for YamlFrontMatterExtension {}

impl ParserExtension for YamlFrontMatterExtension {
    fn extend(&self, parser_builder: Builder) -> Builder {
        parser_builder.custom_block_parser_factory(Factory::new(Arc::clone(
            &self.front_matter_parser_factory,
        )))
    }
}

impl YamlFrontMatterExtension {
    pub fn create() -> Self {
        Self::create_with_parser(YamlSubsetParserFactory)
    }

    pub fn create_with_parser<F: FrontMatterParserFactory + 'static>(parser: F) -> Self {
        Self::new(Arc::new(parser))
    }
}
