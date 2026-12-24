//! Extension for footnotes with syntax like GitHub Flavored Markdown
//!
//! See [`FootnotesExtension`].

mod footnote_definition;
mod footnote_reference;
mod footnotes_extension;
mod inline_footnote;
mod internal;

pub use footnote_definition::FootnoteDefinition;
pub use footnote_reference::FootnoteReference;
pub use footnotes_extension::{Builder, FootnotesExtension};
pub use inline_footnote::InlineFootnote;
