use indexmap::IndexMap;
use rustc_hash::FxBuildHasher;

use crate::node::{CustomNode, Delimited};

/// A node containing text and other inline nodes as children.
pub struct ImageAttributes {
    attributes: IndexMap<String, String, FxBuildHasher>,
}

impl ImageAttributes {
    pub fn new(attributes: IndexMap<String, String, FxBuildHasher>) -> Self {
        Self { attributes }
    }

    pub fn get_attributes(&self) -> &IndexMap<String, String, FxBuildHasher> {
        &self.attributes
    }
}

impl Delimited for ImageAttributes {
    fn get_opening_delimiter(&self) -> Option<&str> {
        Some("{")
    }

    fn get_closing_delimiter(&self) -> Option<&str> {
        Some("}")
    }
}

impl CustomNode for ImageAttributes {
    fn to_string_attributes(&self) -> String {
        let attributes: Vec<_> =
            self.attributes.iter().map(|(name, value)| format!("{name}={value}")).collect();
        format!("imageAttributes={{{}}}", attributes.join(", "))
    }
}
