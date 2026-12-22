use std::any::Any;

use indexmap::IndexMap;
use rustc_hash::FxBuildHasher;

use crate::node::{AbstractVisitor, CustomNode, Node};

use super::YamlFrontMatterNode;

#[derive(Default)]
pub struct YamlFrontMatterVisitor {
    data: IndexMap<String, Vec<String>, FxBuildHasher>,
}

impl YamlFrontMatterVisitor {
    pub fn new() -> Self {
        Self::default()
    }
}

impl<'a> AbstractVisitor<'a> for YamlFrontMatterVisitor {
    fn visit_custom_node(&mut self, node: &'a Node<'a>, custom_node: &'a dyn CustomNode) {
        if let Some(node) = (custom_node as &dyn Any).downcast_ref::<YamlFrontMatterNode>() {
            self.data.insert(node.get_key().to_string(), node.get_values().to_vec());
        } else {
            self.visit_children(node);
        }
    }
}

impl YamlFrontMatterVisitor {
    pub fn get_data(&self) -> &IndexMap<String, Vec<String>, FxBuildHasher> {
        &self.data
    }
}
