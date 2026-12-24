use std::any::TypeId;

use indexmap::{IndexMap, map::Entry};
use rustc_hash::FxBuildHasher;

use crate::internal::util::escaping::Escaping;

use super::Node;

/// A map that can be used to store and look up reference definitions by a label. The labels are case-insensitive and
/// normalized, the same way as for [`LinkReferenceDefinition`](super::LinkReferenceDefinition) nodes.
pub struct DefinitionMap<'a> {
    r#type: TypeId,
    // IndexMap for determinism and to preserve document order
    definitions: IndexMap<String, &'a Node<'a>, FxBuildHasher>,
}

impl<'a> DefinitionMap<'a> {
    /// `type` is the class of the nodes, e.g. `TypeId::of::<LinkReferenceDefinition>()`.
    pub fn new(r#type: TypeId) -> Self {
        Self { r#type, definitions: IndexMap::default() }
    }

    pub fn get_type(&self) -> TypeId {
        self.r#type
    }

    pub fn add_all(&mut self, that: Self) {
        for (label, definition) in that.definitions {
            // Note that keys are already normalized, so we can add them directly
            self.definitions.entry(label).or_insert(definition);
        }
    }

    /// Store a new definition unless one is already in the map. If there is no definition for that label yet, return
    /// `None`. Otherwise, return the existing definition.
    ///
    /// The label is normalized by the definition map before storing.
    pub fn put_if_absent(&mut self, label: &str, definition: &'a Node<'a>) -> Option<&'a Node<'a>> {
        let normalized_label = Escaping::normalize_label_content(label);

        // spec: When there are multiple matching link reference definitions, the first is used
        match self.definitions.entry(normalized_label) {
            Entry::Occupied(entry) => Some(entry.get()),
            Entry::Vacant(entry) => {
                entry.insert(definition);
                None
            }
        }
    }

    /// Look up a definition by label. The label is normalized by the definition map before lookup.
    pub fn get(&self, label: &str) -> Option<&'a Node<'a>> {
        let normalized_label = Escaping::normalize_label_content(label);
        self.definitions.get(&normalized_label).copied()
    }

    pub fn key_set(&self) -> impl Iterator<Item = &str> {
        self.definitions.keys().map(String::as_str)
    }

    pub fn values(&self) -> impl Iterator<Item = &'a Node<'a>> {
        self.definitions.values().copied()
    }
}
