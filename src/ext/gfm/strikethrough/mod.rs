//! Extension for GFM strikethrough using `~~` (GitHub Flavored Markdown)
//!
//! See [`StrikethroughExtension`].

mod internal;
#[expect(clippy::module_inception)]
mod strikethrough;
mod strikethrough_extension;

pub use strikethrough::Strikethrough;
pub use strikethrough_extension::{Builder, StrikethroughExtension};
