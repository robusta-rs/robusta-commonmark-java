//! Extension for GFM tables using "|" pipes (GitHub Flavored Markdown)
//!
//! See [`TablesExtension`].

mod internal;
mod table_block;
mod table_body;
mod table_cell;
mod table_head;
mod table_row;
mod tables_extension;

pub use table_block::TableBlock;
pub use table_body::TableBody;
pub use table_cell::{Alignment, TableCell};
pub use table_head::TableHead;
pub use table_row::TableRow;
pub use tables_extension::{Builder, TablesExtension};
