//! Extension for GitHub Flavored Markdown (GFM) alerts using blockquote syntax
//!
//! See [`AlertsExtension`].

mod alert;
mod alert_title;
mod alerts_extension;
mod internal;

pub use alert::Alert;
pub use alert_title::AlertTitle;
pub use alerts_extension::{AlertsExtension, Builder};
