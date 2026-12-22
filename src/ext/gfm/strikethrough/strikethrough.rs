use crate::node::{CustomNode, Delimited};

/// A strikethrough node containing text and other inline nodes as children.
pub struct Strikethrough {
    delimiter: String,
}

impl CustomNode for Strikethrough {}

impl Strikethrough {
    pub fn new(delimiter: String) -> Self {
        Self { delimiter }
    }
}

impl Delimited for Strikethrough {
    fn get_opening_delimiter(&self) -> Option<&str> {
        Some(&self.delimiter)
    }

    fn get_closing_delimiter(&self) -> Option<&str> {
        Some(&self.delimiter)
    }
}
