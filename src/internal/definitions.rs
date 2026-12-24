use std::any::TypeId;

use rustc_hash::FxHashMap;

use crate::node::{DefinitionMap, Node};

#[derive(Default)]
pub struct Definitions<'a> {
    definitions_by_type: FxHashMap<TypeId, DefinitionMap<'a>>,
}

impl<'a> Definitions<'a> {
    pub fn add_definitions(&mut self, definition_map: DefinitionMap<'a>) {
        if let Some(existing_map) = self.definitions_by_type.get_mut(&definition_map.get_type()) {
            existing_map.add_all(definition_map);
        } else {
            self.definitions_by_type.insert(definition_map.get_type(), definition_map);
        }
    }

    pub fn get_definition(&self, r#type: TypeId, label: &str) -> Option<&'a Node<'a>> {
        self.definitions_by_type.get(&r#type)?.get(label)
    }
}
