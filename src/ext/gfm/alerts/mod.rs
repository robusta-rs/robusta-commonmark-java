//! Extension for GitHub Flavored Markdown (GFM) alerts using blockquote syntax
//!
//! See [`AlertsExtension`].

mod alert;
mod alerts_extension;
mod internal;

pub use alert::Alert;
pub use alerts_extension::{AlertsExtension, Builder};
