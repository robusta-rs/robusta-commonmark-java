//! Extension for turning plain URLs and email addresses into links
//!
//! See [`AutolinkExtension`].

mod autolink_extension;
mod autolink_type;
mod internal;
mod nibor;

pub use autolink_extension::{AutolinkExtension, Builder};
pub use autolink_type::AutolinkType;
