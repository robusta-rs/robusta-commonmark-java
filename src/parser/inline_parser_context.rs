use std::sync::Arc;

use crate::{Arena, node::LinkReferenceDefinition};

use super::delimiter::DelimiterProcessor;

/// Context for inline parsing.
pub trait InlineParserContext<'a> {
    /// The arena to create nodes in.
    fn arena(&self) -> &'a Arena<'a>;

    /// Custom delimiter processors that have been configured with
    /// [`Builder::custom_delimiter_processor`](super::Builder::custom_delimiter_processor).
    fn get_custom_delimiter_processors(&self) -> &[Arc<dyn DelimiterProcessor>];

    /// Look up a [`LinkReferenceDefinition`] for a given label.
    ///
    /// Note that the label is not normalized yet; implementations are responsible for normalizing before lookup.
    fn get_link_reference_definition(&self, label: &str)
    -> Option<&'a LinkReferenceDefinition<'a>>;
}
