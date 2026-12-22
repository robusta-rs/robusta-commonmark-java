use crate::node::CustomBlock;

/// Table block containing a [`TableHead`](super::TableHead) and optionally a [`TableBody`](super::TableBody).
pub struct TableBlock;

impl CustomBlock for TableBlock {}
