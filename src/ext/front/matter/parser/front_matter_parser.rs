use crate::{Arena, node::Node, parser::SourceLine};

/// Parses the content of the front matter block between `---` separators. The implementations should add at least 1 child
/// node to the [`YamlFrontMatterBlock`](crate::ext::front::matter::YamlFrontMatterBlock) to store the result of the
/// parsing.
pub trait FrontMatterParser {
    fn on_next_line<'a>(&mut self, arena: &'a Arena<'a>, block: &'a Node<'a>, line: SourceLine<'a>);

    /// Notifies about finding the line with the ending separator (`---` or `...`, without initial whitespace). Advanced
    /// parsers may be able to determine that the separator is a part of the single-/double-quoted multiline string and
    /// return [`SeparatorRole::Content`] to include it in the front matter content. In this case, front matter parsing
    /// continues until finding another separator. To end the parsing, return [`SeparatorRole::BlockEnd`].
    ///
    /// `block` is the main block node, and `separator` is `---` or `...`. Returns whether the separator is the block end
    /// or a part of the front matter content.
    fn on_ending_separator<'a>(
        &mut self,
        arena: &'a Arena<'a>,
        block: &'a Node<'a>,
        separator: SourceLine<'a>,
    ) -> SeparatorRole;
}

/// Creates a [`FrontMatterParser`] for each front matter block.
pub trait FrontMatterParserFactory: Send + Sync {
    fn create(&self) -> Box<dyn FrontMatterParser>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeparatorRole {
    BlockEnd,
    Content,
}
