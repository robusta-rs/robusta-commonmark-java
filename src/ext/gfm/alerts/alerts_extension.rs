use rustc_hash::FxHashSet;

use crate::{
    Extension,
    parser::{self, ParserExtension},
};

use super::internal::alert_post_processor::AlertPostProcessor;

const STANDARD_TYPES: [&str; 5] = ["NOTE", "TIP", "IMPORTANT", "WARNING", "CAUTION"];

/// Extension for GFM alerts using `[!TYPE]` syntax (GitHub Flavored Markdown).
///
/// Create with [`Self::create`] or [`Self::builder`] and configure on the parser builder
/// ([`parser::Builder::extensions`]). Parsed alerts become [`Alert`](super::Alert) blocks.
pub struct AlertsExtension {
    custom_types: FxHashSet<String>,
}

impl AlertsExtension {
    fn new(builder: Builder) -> Self {
        Self { custom_types: builder.custom_types }
    }

    pub fn create() -> Self {
        Self::builder().build()
    }

    pub fn builder() -> Builder {
        Builder::default()
    }
}

impl Extension for AlertsExtension {}

impl ParserExtension for AlertsExtension {
    fn extend(&self, parser_builder: parser::Builder) -> parser::Builder {
        let mut allowed_types = self.custom_types.clone();
        allowed_types.extend(STANDARD_TYPES.map(String::from));
        parser_builder.post_processor(AlertPostProcessor::new(allowed_types))
    }
}

/// Builder for configuring the alerts extension.
#[derive(Default)]
pub struct Builder {
    custom_types: FxHashSet<String>,
}

impl Builder {
    /// Adds a custom alert type.
    ///
    /// # Panics
    ///
    /// If the type is empty or not uppercase.
    #[must_use]
    pub fn add_custom_type(mut self, r#type: &str) -> Self {
        assert!(!r#type.is_empty(), "Type must not be empty");
        assert!(r#type == r#type.to_uppercase(), "Type must be uppercase: {type}");
        self.custom_types.insert(r#type.to_string());
        self
    }

    /// Returns the configured extension.
    pub fn build(self) -> AlertsExtension {
        AlertsExtension::new(self)
    }
}
