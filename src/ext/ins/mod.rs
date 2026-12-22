//! Extension for ins (underline) using `++`
//!
//! See [`InsExtension`].

#[expect(clippy::module_inception)]
mod ins;
mod ins_extension;
mod internal;

pub use ins::Ins;
pub use ins_extension::InsExtension;
