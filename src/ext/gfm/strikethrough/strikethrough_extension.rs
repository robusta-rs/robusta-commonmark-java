use crate::{
    Extension,
    parser::{self, ParserExtension},
};

use super::internal::strikethrough_delimiter_processor::StrikethroughDelimiterProcessor;

/// Extension for GFM strikethrough using `~` or `~~` (GitHub Flavored Markdown).
///
/// Example input:
///
/// ```markdown
/// ~foo~ or ~~bar~~
/// ```
///
/// Create the extension with [`Self::create`] and then add it to the parser builder
/// ([`parser::Builder::extensions`]):
///
/// ```
/// use robusta_commonmark_java::{ext::gfm::strikethrough::StrikethroughExtension, parser::Parser};
///
/// let parser = Parser::builder().extensions([&StrikethroughExtension::create() as _]).build();
/// ```
///
/// The parsed strikethrough text regions are turned into [`Strikethrough`](super::Strikethrough) nodes.
///
/// If you have another extension that only uses a single tilde (`~`) syntax, you will have to configure this
/// [`StrikethroughExtension`] to only accept the double tilde syntax, like this:
///
/// ```
/// # use robusta_commonmark_java::ext::gfm::strikethrough::StrikethroughExtension;
/// StrikethroughExtension::builder().require_two_tildes(true).build();
/// ```
///
/// If you don't do that, there's a conflict between the two extensions and constructing the parser panics.
pub struct StrikethroughExtension {
    require_two_tildes: bool,
}

impl StrikethroughExtension {
    fn new(builder: &Builder) -> Self {
        Self { require_two_tildes: builder.require_two_tildes }
    }

    /// The extension with default options
    pub fn create() -> Self {
        Self::builder().build()
    }

    /// A builder to configure the behavior of the extension
    pub fn builder() -> Builder {
        Builder::default()
    }
}

impl Extension for StrikethroughExtension {}

impl ParserExtension for StrikethroughExtension {
    fn extend(&self, parser_builder: parser::Builder) -> parser::Builder {
        parser_builder.custom_delimiter_processor(StrikethroughDelimiterProcessor::new(
            self.require_two_tildes,
        ))
    }
}

/// Builder for configuring a [`StrikethroughExtension`].
#[derive(Default)]
pub struct Builder {
    require_two_tildes: bool,
}

impl Builder {
    /// Whether two tilde characters (`~~`) are required for strikethrough or whether one is also enough. Default is
    /// `false`; both a single tilde and two tildes can be used for strikethrough.
    #[must_use]
    pub fn require_two_tildes(mut self, require_two_tildes: bool) -> Self {
        self.require_two_tildes = require_two_tildes;
        self
    }

    /// Returns the configured extension.
    pub fn build(self) -> StrikethroughExtension {
        StrikethroughExtension::new(&self)
    }
}
