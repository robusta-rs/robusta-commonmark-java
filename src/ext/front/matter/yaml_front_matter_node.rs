use std::cell::{Ref, RefCell};

use crate::node::CustomNode;

pub struct YamlFrontMatterNode {
    key: RefCell<String>,
    values: RefCell<Vec<String>>,
}

impl CustomNode for YamlFrontMatterNode {}

impl YamlFrontMatterNode {
    pub fn new(key: String, values: Vec<String>) -> Self {
        Self { key: RefCell::new(key), values: RefCell::new(values) }
    }

    pub fn get_key(&self) -> Ref<'_, str> {
        Ref::map(self.key.borrow(), String::as_str)
    }

    pub fn set_key(&self, key: String) {
        self.key.replace(key);
    }

    pub fn get_values(&self) -> Ref<'_, [String]> {
        Ref::map(self.values.borrow(), Vec::as_slice)
    }

    pub fn set_values(&self, values: Vec<String>) {
        self.values.replace(values);
    }
}
