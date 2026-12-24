use std::mem;

use robusta_commonmark_java::{
    Arena,
    ext::front::matter::{
        YamlFrontMatterExtension, YamlFrontMatterRawContent,
        parser::{
            FrontMatterParser, FrontMatterParserFactory, RawContentParser, SeparatorRole,
            YamlSubsetParser,
        },
    },
    node::{Node, NodeData},
    parser::SourceLine,
};

use crate::common::yaml_front_matter_test_case::{
    assert_front_matter_data, assert_rendering, get_front_matter_content,
};

#[test]
fn separator_can_be_part_of_raw_content() {
    let extension = YamlFrontMatterExtension::create_with_parser(Factory);
    let input = "---\nstring: '\n---\n'\n...\n\ngreat";

    assert_eq!(get_front_matter_content(&extension, input), "string: '\n---\n'\n");
    assert_rendering(&extension, input, "<p>great</p>\n");
}

#[test]
fn built_in_parsers_continue_after_separator() {
    let input = "---\na: 1\n---\n  - 2\nb: 3\n...\n\ngreat";

    let extension = YamlFrontMatterExtension::create_with_parser(WrapperFactory(|| {
        Box::new(YamlSubsetParser::new())
    }));
    assert_front_matter_data(&extension, input, &[("a", &["1", "2"]), ("b", &["3"])]);

    let extension = YamlFrontMatterExtension::create_with_parser(WrapperFactory(|| {
        Box::new(RawContentParser::new())
    }));
    assert_eq!(get_front_matter_content(&extension, input), "a: 1\n  - 2\nb: 3\n");
}

/// Allows testing [`SeparatorRole::Content`]
#[derive(Default)]
struct CustomParser {
    content: String,
    separator_as_content: bool,
}

impl FrontMatterParser for CustomParser {
    fn on_next_line<'a>(&mut self, _: &'a Arena<'a>, _block: &'a Node<'a>, line: SourceLine<'a>) {
        self.content.push_str(line.get_content());
        self.content.push('\n');
    }

    fn on_ending_separator<'a>(
        &mut self,
        arena: &'a Arena<'a>,
        block: &'a Node<'a>,
        separator: SourceLine<'a>,
    ) -> SeparatorRole {
        if self.separator_as_content {
            let node = YamlFrontMatterRawContent::new(mem::take(&mut self.content));
            block.append_child(arena.alloc(NodeData::CustomNode(Box::new(node))));
            SeparatorRole::BlockEnd
        } else {
            self.content.push_str(separator.get_content());
            self.content.push('\n');
            self.separator_as_content = true;
            SeparatorRole::Content
        }
    }
}

struct Factory;

impl FrontMatterParserFactory for Factory {
    fn create(&self) -> Box<dyn FrontMatterParser> {
        Box::new(CustomParser::default())
    }
}

/// Wraps a built-in parser, and keeps the first separator as content
struct WrapperParser {
    parser: Box<dyn FrontMatterParser>,
    separator_seen: bool,
}

impl FrontMatterParser for WrapperParser {
    fn on_next_line<'a>(
        &mut self,
        arena: &'a Arena<'a>,
        block: &'a Node<'a>,
        line: SourceLine<'a>,
    ) {
        self.parser.on_next_line(arena, block, line);
    }

    fn on_ending_separator<'a>(
        &mut self,
        arena: &'a Arena<'a>,
        block: &'a Node<'a>,
        separator: SourceLine<'a>,
    ) -> SeparatorRole {
        let role = self.parser.on_ending_separator(arena, block, separator);
        if mem::replace(&mut self.separator_seen, true) { role } else { SeparatorRole::Content }
    }
}

struct WrapperFactory(fn() -> Box<dyn FrontMatterParser>);

impl FrontMatterParserFactory for WrapperFactory {
    fn create(&self) -> Box<dyn FrontMatterParser> {
        Box::new(WrapperParser { parser: (self.0)(), separator_seen: false })
    }
}
