use rustc_hash::FxHashMap;

use crate::node::{LinkReferenceDefinition, Node};

use super::util::escaping::Escaping;

#[derive(Default)]
pub struct LinkReferenceDefinitions<'a> {
    definitions: FxHashMap<String, &'a LinkReferenceDefinition<'a>>,
}

impl<'a> LinkReferenceDefinitions<'a> {
    pub fn add(&mut self, node: &'a Node<'a>) {
        if let Some(definition) = node.as_link_reference_definition() {
            let normalized_label = Escaping::normalize_label_content(definition.get_label());

            // spec: When there are multiple matching link reference definitions, the first is used
            self.definitions.entry(normalized_label).or_insert(definition);
        }
    }

    pub fn get(&self, label: &str) -> Option<&'a LinkReferenceDefinition<'a>> {
        let normalized_label = Escaping::normalize_label_content(label);
        self.definitions.get(&normalized_label).copied()
    }
}
