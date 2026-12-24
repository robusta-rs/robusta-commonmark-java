use crate::{
    Extension,
    parser::{self, ParserExtension},
};

use super::{AutolinkType, internal::autolink_post_processor::AutolinkPostProcessor};

/// Extension for automatically turning plain URLs and email addresses into links.
///
/// Create it with [`Self::create`] and then configure it on the parser builder ([`parser::Builder::extensions`]).
///
/// The parsed links are turned into normal [`Link`](crate::node::Link) nodes.
pub struct AutolinkExtension {
    link_types: Vec<AutolinkType>,
}

impl AutolinkExtension {
    fn new(builder: Builder) -> Self {
        Self { link_types: builder.link_types }
    }

    /// The extension with default options
    pub fn create() -> Self {
        Self::builder().build()
    }

    /// A builder to configure the behavior of the extension
    pub fn builder() -> Builder {
        Builder { link_types: vec![AutolinkType::Url, AutolinkType::Email, AutolinkType::Www] }
    }
}

impl Extension for AutolinkExtension {}

impl ParserExtension for AutolinkExtension {
    fn extend(&self, parser_builder: parser::Builder) -> parser::Builder {
        parser_builder.post_processor(AutolinkPostProcessor::new(&self.link_types))
    }
}

/// Builder for configuring an [`AutolinkExtension`].
pub struct Builder {
    link_types: Vec<AutolinkType>,
}

impl Builder {
    /// The link types that should be converted. By default, all [`AutolinkType`]s are converted.
    ///
    /// # Panics
    ///
    /// Panics if `link_types` is empty.
    #[must_use]
    pub fn link_types<I: IntoIterator<Item = AutolinkType>>(mut self, link_types: I) -> Self {
        self.link_types = link_types.into_iter().collect();
        assert!(!self.link_types.is_empty(), "link_types must not be empty");
        self
    }

    /// Returns the configured extension.
    pub fn build(self) -> AutolinkExtension {
        AutolinkExtension::new(self)
    }
}
