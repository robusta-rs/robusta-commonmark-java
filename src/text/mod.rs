//! Text processing utilities for parsing and rendering, exported for use by extensions

mod ascii_matcher;
mod char_matcher;
mod characters;

pub use ascii_matcher::{AsciiMatcher, Builder};
pub use char_matcher::CharMatcher;
pub use characters::Characters;
