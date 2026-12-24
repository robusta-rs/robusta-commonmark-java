use rustc_hash::FxHashSet;

use crate::{
    Extension,
    parser::{self, ParserExtension},
};

use super::internal::alert_block_parser::Factory;

/// Extension for GFM alerts using `[!TYPE]` syntax (GitHub Flavored Markdown).
///
/// Create with [`Self::create`] or [`Self::builder`] and configure on the parser builder
/// ([`parser::Builder::extensions`]). Parsed alerts become [`Alert`](super::Alert) blocks. If custom alert titles are
/// allowed via [`Builder::allow_custom_titles`], the inline formatting of those titles will be parsed into
/// [`AlertTitle`](super::AlertTitle) nodes.
///
/// The [default configuration](Self::create) of this extension will match GFM exactly, with the following exceptions:
///
/// - Alert markers take precedence over
///   [shortcut reference links](https://spec.commonmark.org/current/#shortcut-reference-link).
/// - Alerts with no content are allowed. Example:
///
///   ```markdown
///   <!-- Valid -->
///   > [!NOTE]
///
///   <!-- Also valid if custom titles are allowed -->
///   > [!NOTE] Custom title
///   ```
/// - Lazy continuation is not allowed between the marker and the body text. Example:
///
///   ```markdown
///   > [!NOTE]
///   Lazy body text will be parsed as a new paragraph
///   ```
pub struct AlertsExtension {
    allowed_types: FxHashSet<String>,
    custom_titles_allowed: bool,
    nested_alerts_allowed: bool,
}

impl AlertsExtension {
    /// The standard GitHub Flavored Markdown (GFM) types that the extension enables by default. These can be
    /// overwritten with [`Builder::set_allowed_types`].
    pub const STANDARD_TYPES: [&str; 5] = ["NOTE", "TIP", "IMPORTANT", "WARNING", "CAUTION"];

    fn new(builder: Builder) -> Self {
        Self {
            allowed_types: builder.allowed_types,
            custom_titles_allowed: builder.custom_titles_allowed,
            nested_alerts_allowed: builder.nested_alerts_allowed,
        }
    }

    pub fn create() -> Self {
        Self::builder().build()
    }

    pub fn builder() -> Builder {
        Builder {
            allowed_types: Self::STANDARD_TYPES.map(String::from).into_iter().collect(),
            custom_titles_allowed: false,
            nested_alerts_allowed: false,
        }
    }
}

impl Extension for AlertsExtension {}

impl ParserExtension for AlertsExtension {
    fn extend(&self, parser_builder: parser::Builder) -> parser::Builder {
        parser_builder.custom_block_parser_factory(Factory::new(
            self.allowed_types.clone(),
            self.custom_titles_allowed,
            self.nested_alerts_allowed,
        ))
    }
}

/// Builder for configuring the alerts extension.
pub struct Builder {
    allowed_types: FxHashSet<String>,
    custom_titles_allowed: bool,
    nested_alerts_allowed: bool,
}

impl Builder {
    /// Sets which alert types will be recognized and parsed into [`Alert`](super::Alert) blocks, completely overwriting
    /// any previous configuration.
    ///
    /// By default, [`AlertsExtension::STANDARD_TYPES`] are used. See also [`Self::add_custom_type`].
    ///
    /// # Panics
    ///
    /// If there are no types, or if a type is empty or not uppercase.
    #[must_use]
    pub fn set_allowed_types<'t, I: IntoIterator<Item = &'t str>>(
        mut self,
        allowed_types: I,
    ) -> Self {
        self.allowed_types = allowed_types
            .into_iter()
            .inspect(|r#type| Self::validate_type(r#type))
            .map(String::from)
            .collect();
        assert!(!self.allowed_types.is_empty(), "allowed_types must not be empty");
        self
    }

    /// Adds a custom alert type. See also [`Self::set_allowed_types`].
    ///
    /// # Panics
    ///
    /// If the type is empty or not uppercase.
    #[must_use]
    pub fn add_custom_type(mut self, r#type: &str) -> Self {
        Self::validate_type(r#type);
        self.allowed_types.insert(r#type.to_string());
        self
    }

    /// Allows or disallows custom titles on alerts. Inline formatting is supported within these titles.
    ///
    /// See [`AlertTitle`](super::AlertTitle).
    #[must_use]
    pub fn allow_custom_titles(mut self, allow: bool) -> Self {
        self.custom_titles_allowed = allow;
        self
    }

    /// Allows or disallows parsing alerts within non-root blocks ([`Document`](crate::node::Document)).
    ///
    /// When disallowed, if an alert appears within another block, it will be parsed as a regular
    /// [`BlockQuote`](crate::node::BlockQuote).
    ///
    /// Note that even when this is allowed, [`parser::Builder::max_open_block_parsers`] will be respected.
    #[must_use]
    pub fn allow_nested_alerts(mut self, allow: bool) -> Self {
        self.nested_alerts_allowed = allow;
        self
    }

    /// Returns the configured extension.
    pub fn build(self) -> AlertsExtension {
        AlertsExtension::new(self)
    }

    /// Checks whether an alert type is valid.
    fn validate_type(r#type: &str) {
        assert!(!r#type.is_empty(), "Type must not be empty");
        assert!(r#type == r#type.to_uppercase(), "Type must be uppercase: {type}");
    }
}
