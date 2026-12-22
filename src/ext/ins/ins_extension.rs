use crate::{
    Extension,
    parser::{Builder, ParserExtension},
};

use super::internal::ins_delimiter_processor::InsDelimiterProcessor;

/// Extension for ins using `++`
///
/// Create it with [`Self::create`] and then configure it on the parser builder ([`Builder::extensions`]).
///
/// The parsed ins text regions are turned into [`Ins`](super::Ins) nodes.
pub struct InsExtension(());

impl InsExtension {
    pub fn create() -> Self {
        Self(())
    }
}

impl Extension for InsExtension {}

impl ParserExtension for InsExtension {
    fn extend(&self, parser_builder: Builder) -> Builder {
        parser_builder.custom_delimiter_processor(InsDelimiterProcessor)
    }
}
