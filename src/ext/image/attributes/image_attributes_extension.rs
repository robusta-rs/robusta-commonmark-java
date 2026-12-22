use crate::{
    Extension,
    parser::{Builder, ParserExtension},
};

use super::internal::image_attributes_delimiter_processor::ImageAttributesDelimiterProcessor;

/// Extension for adding attributes to image nodes.
///
/// Create it with [`Self::create`] and then configure it on the parser builder ([`Builder::extensions`]).
pub struct ImageAttributesExtension(());

impl ImageAttributesExtension {
    pub fn create() -> Self {
        Self(())
    }
}

impl Extension for ImageAttributesExtension {}

impl ParserExtension for ImageAttributesExtension {
    fn extend(&self, parser_builder: Builder) -> Builder {
        parser_builder.custom_delimiter_processor(ImageAttributesDelimiterProcessor)
    }
}
