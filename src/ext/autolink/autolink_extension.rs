use crate::{
    Extension,
    parser::{Builder, ParserExtension},
};

use super::internal::autolink_post_processor::AutolinkPostProcessor;

/// Extension for automatically turning plain URLs and email addresses into links.
///
/// Create it with [`Self::create`] and then configure it on the parser builder ([`Builder::extensions`]).
///
/// The parsed links are turned into normal [`Link`](crate::node::Link) nodes.
pub struct AutolinkExtension(());

impl AutolinkExtension {
    pub fn create() -> Self {
        Self(())
    }
}

impl Extension for AutolinkExtension {}

impl ParserExtension for AutolinkExtension {
    fn extend(&self, parser_builder: Builder) -> Builder {
        parser_builder.post_processor(AutolinkPostProcessor::new())
    }
}
