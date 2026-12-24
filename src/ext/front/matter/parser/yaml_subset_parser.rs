use std::sync::LazyLock;

use regex::Regex;

use crate::{
    Arena,
    ext::front::matter::{
        YamlFrontMatterNode,
        internal::yaml_front_matter_block_parser::{DOT, S, regex},
    },
    node::{Node, NodeData},
    parser::SourceLine,
};

use super::{FrontMatterParser, FrontMatterParserFactory, SeparatorRole};

static REGEX_METADATA: LazyLock<Regex> =
    LazyLock::new(|| regex(&format!("^[ ]{{0,3}}([A-Za-z0-9._-]+):{S}*({DOT}*)$")));
static REGEX_METADATA_LIST: LazyLock<Regex> =
    LazyLock::new(|| regex(&format!("^[ ]+-{S}*({DOT}*)$")));
static REGEX_METADATA_LITERAL: LazyLock<Regex> =
    LazyLock::new(|| regex(&format!("^{S}*({DOT}*)$")));

/// Parses a subset of YAML into [`YamlFrontMatterNode`]s.
#[derive(Default)]
pub struct YamlSubsetParser {
    in_literal: bool,
    current_key: Option<String>,
    current_values: Vec<String>,
}

impl YamlSubsetParser {
    pub fn new() -> Self {
        Self::default()
    }
}

impl FrontMatterParser for YamlSubsetParser {
    fn on_next_line<'a>(
        &mut self,
        arena: &'a Arena<'a>,
        block: &'a Node<'a>,
        line: SourceLine<'a>,
    ) {
        let line = line.get_content();
        if let Some(captures) = REGEX_METADATA.captures(line) {
            if let Some(current_key) = &self.current_key {
                block.append_child(self.create_node(arena, current_key));
            }

            let (_, [key, value]) = captures.extract();
            self.in_literal = value == "|";
            self.current_key = Some(key.to_string());
            self.current_values.clear();
            if !self.in_literal && !value.is_empty() {
                self.current_values.push(Self::parse_string(value));
            }
        } else if self.in_literal {
            if let Some(captures) = REGEX_METADATA_LITERAL.captures(line) {
                let value = captures[1].trim_matches(|c| c <= ' ');
                if let [current_value] = self.current_values.as_mut_slice() {
                    current_value.push('\n');
                    current_value.push_str(value);
                } else {
                    self.current_values.push(value.to_string());
                }
            }
        } else if let Some(captures) = REGEX_METADATA_LIST.captures(line) {
            self.current_values.push(Self::parse_string(&captures[1]));
        }
    }

    fn on_ending_separator<'a>(
        &mut self,
        arena: &'a Arena<'a>,
        block: &'a Node<'a>,
        _separator: SourceLine<'a>,
    ) -> SeparatorRole {
        if let Some(current_key) = &self.current_key {
            block.append_child(self.create_node(arena, current_key));
        }
        SeparatorRole::BlockEnd
    }
}

impl YamlSubsetParser {
    fn create_node<'a>(&self, arena: &'a Arena<'a>, current_key: &str) -> &'a Node<'a> {
        let node = YamlFrontMatterNode::new(current_key.to_string(), self.current_values.clone());
        arena.alloc(NodeData::CustomNode(Box::new(node)))
    }

    fn parse_string(s: &str) -> String {
        // Limited parsing of https://yaml.org/spec/1.2.2/#73-flow-scalar-styles
        // We assume input is well-formed and otherwise treat it as a plain string. In a real
        // parser, e.g. `'foo` would be invalid because it's missing a trailing `'`.
        // A value that is only a quote is a plain string too, where Java throws an exception.
        if let Some(inner) = s.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')) {
            inner.replace("''", "'")
        } else if let Some(inner) = s.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
            // Only support escaped `\` and `"`, nothing else.
            inner.replace("\\\"", "\"").replace("\\\\", "\\")
        } else {
            s.to_string()
        }
    }
}

pub struct YamlSubsetParserFactory;

impl FrontMatterParserFactory for YamlSubsetParserFactory {
    fn create(&self) -> Box<dyn FrontMatterParser> {
        Box::new(YamlSubsetParser::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regexes_match_as_in_java() {
        for line_terminator in ['\n', '\r', '\u{85}', '\u{2028}', '\u{2029}'] {
            assert!(!REGEX_METADATA.is_match(&format!("key: foo{line_terminator}")));
            assert!(!REGEX_METADATA_LIST.is_match(&format!(" - foo{line_terminator}")));
            assert!(!REGEX_METADATA_LITERAL.is_match(&format!("foo{line_terminator}")));
        }
    }
}
