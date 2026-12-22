use std::{borrow::Cow, sync::LazyLock};

use rustc_hash::FxHashMap;

static NAMED_CHARACTER_REFERENCES: LazyLock<FxHashMap<&str, &str>> =
    LazyLock::new(Html5Entities::read_entities);
const ENTITIES: &str = include_str!("entities.properties");

pub struct Html5Entities;

impl Html5Entities {
    pub fn entity_to_string(input: &str) -> Cow<'_, str> {
        let Some(value) = input.strip_prefix('&').and_then(|input| input.strip_suffix(';')) else {
            return Cow::Borrowed(input);
        };

        if let Some(value) = value.strip_prefix('#') {
            let code_point = match value.strip_prefix(['x', 'X']) {
                Some(value) => u32::from_str_radix(value, 16),
                None => value.parse(),
            };

            // spec: Invalid Unicode code points will be replaced by the REPLACEMENT CHARACTER (`U+FFFD`). For security
            // reasons, the code point `U+0000` will also be replaced by `U+FFFD`.
            match code_point.ok().and_then(char::from_u32) {
                None | Some('\0') => Cow::Borrowed("\u{FFFD}"),
                Some(c) => Cow::Owned(c.to_string()),
            }
        } else {
            Cow::Borrowed(NAMED_CHARACTER_REFERENCES.get(value).copied().unwrap_or(input))
        }
    }

    fn read_entities() -> FxHashMap<&'static str, &'static str> {
        let mut entities: FxHashMap<_, _> =
            ENTITIES.lines().filter_map(|line| line.split_once('=')).collect();
        entities.insert("NewLine", "\n");
        entities
    }
}
