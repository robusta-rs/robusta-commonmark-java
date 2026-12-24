use std::any::Any;

use indexmap::IndexMap;
use rustc_hash::FxBuildHasher;

use crate::node::{AbstractVisitor, CustomNode, Node};

use super::{YamlFrontMatterNode, YamlFrontMatterRawContent};

#[derive(Default)]
pub struct YamlFrontMatterVisitor {
    present: bool,
    data: IndexMap<String, Vec<String>, FxBuildHasher>,
    content: String,
}

impl YamlFrontMatterVisitor {
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads the YAML front matter metadata, if the Markdown document has the front matter and the extension uses
    /// [`YamlSubsetParser`](super::parser::YamlSubsetParser) (default).
    ///
    /// Returns the data stored in YAML front matter or an empty map.
    pub fn read_data<'a>(document: &'a Node<'a>) -> IndexMap<String, Vec<String>, FxBuildHasher> {
        let mut visitor = Self::new();
        document.accept(&mut visitor);
        visitor.data
    }

    /// Reads the raw content of the front matter, if the Markdown document has the front matter and the extension uses
    /// [`RawContentParser`](super::parser::RawContentParser).
    ///
    /// Returns the raw content of the front matter as a string or an empty string.
    pub fn read_raw_content<'a>(document: &'a Node<'a>) -> String {
        let mut visitor = Self::new();
        document.accept(&mut visitor);
        visitor.content
    }
}

impl<'a> AbstractVisitor<'a> for YamlFrontMatterVisitor {
    fn visit_custom_node(&mut self, node: &'a Node<'a>, custom_node: &'a dyn CustomNode) {
        let custom = custom_node as &dyn Any;
        if let Some(node) = custom.downcast_ref::<YamlFrontMatterNode>() {
            self.data.insert(node.get_key().to_string(), node.get_values().to_vec());
            self.present = true;
        } else if let Some(node) = custom.downcast_ref::<YamlFrontMatterRawContent>() {
            self.content = node.get_content().to_string();
            self.present = true;
        } else {
            self.visit_children(node);
        }
    }
}

impl YamlFrontMatterVisitor {
    /// Returns the YAML front matter metadata, if the Markdown document has the front matter and the extension uses
    /// [`YamlSubsetParser`](super::parser::YamlSubsetParser) (default), or an empty map.
    pub fn get_data(&self) -> &IndexMap<String, Vec<String>, FxBuildHasher> {
        &self.data
    }

    /// Returns the raw content of the front matter, if the Markdown document has the front matter and the extension uses
    /// [`RawContentParser`](super::parser::RawContentParser), or an empty string.
    pub fn get_raw_content(&self) -> &str {
        &self.content
    }

    pub fn is_front_matter_present(&self) -> bool {
        self.present
    }
}
