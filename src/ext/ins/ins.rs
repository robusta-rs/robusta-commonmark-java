use crate::node::{CustomNode, Delimited};

const DELIMITER: &str = "++";

/// An ins node containing text and other inline nodes as children.
pub struct Ins;

impl CustomNode for Ins {}

impl Delimited for Ins {
    fn get_opening_delimiter(&self) -> Option<&str> {
        Some(DELIMITER)
    }

    fn get_closing_delimiter(&self) -> Option<&str> {
        Some(DELIMITER)
    }
}
