use std::cell::{Ref, RefCell};

use crate::node::CustomNode;

pub struct YamlFrontMatterRawContent {
    content: RefCell<String>,
}

impl CustomNode for YamlFrontMatterRawContent {}

impl YamlFrontMatterRawContent {
    pub fn new(content: String) -> Self {
        Self { content: RefCell::new(content) }
    }

    pub fn get_content(&self) -> Ref<'_, str> {
        Ref::map(self.content.borrow(), String::as_str)
    }

    pub fn set_content(&self, content: String) {
        self.content.replace(content);
    }
}
