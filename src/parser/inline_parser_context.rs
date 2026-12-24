use std::{any::TypeId, sync::Arc};

use crate::{
    Arena,
    node::{LinkReferenceDefinition, Node},
};

use super::{
    beta::{InlineContentParserFactory, LinkProcessor},
    delimiter::DelimiterProcessor,
};

/// Context for inline parsing.
///
/// *This trait is not intended to be implemented by clients.*
pub trait InlineParserContext<'a> {
    /// The arena to create nodes in.
    fn arena(&self) -> &'a Arena<'a>;

    /// Custom inline content parsers that have been configured with
    /// [`Builder::custom_inline_content_parser_factory`](super::Builder::custom_inline_content_parser_factory).
    fn get_custom_inline_content_parser_factories(&self) -> &[Box<dyn InlineContentParserFactory>];

    /// Custom delimiter processors that have been configured with
    /// [`Builder::custom_delimiter_processor`](super::Builder::custom_delimiter_processor).
    fn get_custom_delimiter_processors(&self) -> &[Arc<dyn DelimiterProcessor>];

    /// Custom link processors that have been configured with
    /// [`Builder::link_processor`](super::Builder::link_processor).
    fn get_custom_link_processors(&self) -> &[Box<dyn LinkProcessor>];

    /// Custom link markers that have been configured with [`Builder::link_marker`](super::Builder::link_marker).
    fn get_custom_link_markers(&self) -> &[char];

    /// The limit configured with [`Builder::max_inline_nesting`](super::Builder::max_inline_nesting).
    fn get_max_inline_nesting(&self) -> usize;

    /// Look up a [`LinkReferenceDefinition`] for a given label.
    ///
    /// Note that the passed in label does not need to be normalized; implementations are responsible for doing the
    /// normalization before lookup.
    #[deprecated(note = "use `get_definition` with `LinkReferenceDefinition` instead")]
    fn get_link_reference_definition(&self, label: &str)
    -> Option<&'a LinkReferenceDefinition<'a>>;

    /// Look up a definition of a type for a given label, e.g. of `TypeId::of::<LinkReferenceDefinition>()`.
    ///
    /// Note that the passed in label does not need to be normalized; implementations are responsible for doing the
    /// normalization before lookup.
    fn get_definition(&self, r#type: TypeId, label: &str) -> Option<&'a Node<'a>>;
}
