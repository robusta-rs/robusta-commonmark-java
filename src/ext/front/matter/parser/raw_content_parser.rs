use crate::{
    Arena,
    ext::front::matter::YamlFrontMatterRawContent,
    node::{Node, NodeData},
    parser::SourceLine,
};

use super::{FrontMatterParser, FrontMatterParserFactory, SeparatorRole};

/// Keeps the front matter as it is, in a [`YamlFrontMatterRawContent`] node.
#[derive(Default)]
pub struct RawContentParser {
    content: String,
}

impl RawContentParser {
    pub fn new() -> Self {
        Self::default()
    }
}

impl FrontMatterParser for RawContentParser {
    fn on_next_line<'a>(&mut self, _: &'a Arena<'a>, _block: &'a Node<'a>, line: SourceLine<'a>) {
        self.content.push_str(line.get_content());
        self.content.push('\n');
    }

    fn on_ending_separator<'a>(
        &mut self,
        arena: &'a Arena<'a>,
        block: &'a Node<'a>,
        _separator: SourceLine<'a>,
    ) -> SeparatorRole {
        let node = YamlFrontMatterRawContent::new(self.content.clone());
        block.append_child(arena.alloc(NodeData::CustomNode(Box::new(node))));
        SeparatorRole::BlockEnd
    }
}

pub struct RawContentParserFactory;

impl FrontMatterParserFactory for RawContentParserFactory {
    fn create(&self) -> Box<dyn FrontMatterParser> {
        Box::new(RawContentParser::new())
    }
}
