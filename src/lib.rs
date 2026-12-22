//! A Rust port of [commonmark-java](https://github.com/commonmark/commonmark-java)'s Markdown parser.
//!
//! ```
//! use robusta_commonmark_java::{Arena, parser::Parser};
//!
//! let arena = Arena::new();
//! let parser = Parser::builder().build();
//! let document = parser.parse(&arena, "This is *Markdown*");
//!
//! let paragraph = document.get_first_child().unwrap();
//! let text = paragraph.get_first_child().unwrap().as_text().unwrap();
//! assert_eq!(text.get_literal(), "This is ");
//! ```

mod arena;
pub mod ext;
mod extension;
mod internal;
pub mod node;
pub mod parser;
pub mod text;

pub use arena::Arena;
pub use extension::Extension;
