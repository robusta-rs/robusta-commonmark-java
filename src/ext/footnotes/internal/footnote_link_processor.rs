use std::any::TypeId;

use crate::{
    ext::footnotes::{FootnoteDefinition, FootnoteReference, InlineFootnote},
    node::{LinkReferenceDefinition, Node, NodeData, Text},
    parser::{
        InlineParserContext,
        beta::{LinkInfo, LinkProcessor, LinkResult, Scanner},
    },
};

/// For turning e.g. `[^foo]` into a [`FootnoteReference`], and `^[foo]` into an [`InlineFootnote`].
pub struct FootnoteLinkProcessor;

impl LinkProcessor for FootnoteLinkProcessor {
    fn process<'a>(
        &self,
        link_info: &dyn LinkInfo<'a>,
        scanner: &mut Scanner<'a>,
        context: &dyn InlineParserContext<'a>,
    ) -> Option<LinkResult<'a>> {
        let arena = context.arena();

        let marker = link_info.marker().and_then(Node::as_text).map(Text::get_literal);
        if marker == Some("^") {
            // An inline footnote like ^[footnote text]. Note that we only get the marker here if the option is enabled
            // on the extension.
            let inline_footnote = arena.alloc(NodeData::CustomNode(Box::new(InlineFootnote)));
            return Some(
                LinkResult::wrap_text_in(inline_footnote, link_info.after_text_bracket())
                    .include_marker(),
            );
        }

        if link_info.destination().is_some() {
            // If it's an inline link, it can't be a footnote reference
            return LinkResult::none();
        }

        let text = link_info.text(scanner);
        let Some(label) = text.strip_prefix('^') else {
            // Footnote reference needs to start with [^
            return LinkResult::none();
        };

        if let Some(link_label) = link_info.label()
            && context.get_definition(TypeId::of::<LinkReferenceDefinition>(), link_label).is_some()
        {
            // If there's a label after the text and the label has a definition -> it's a link, and it should take
            // preference, e.g. in `[^foo][bar]` if `[bar]` has a definition, `[^foo]` won't be a footnote reference.
            return LinkResult::none();
        }

        // Check if we have a definition, otherwise ignore (same behavior as for link reference definitions).
        // Note that the definition parser already checked the syntax of the label, we don't need to check again.
        let def = context.get_definition(TypeId::of::<FootnoteDefinition>(), label);
        if def.is_none() {
            return LinkResult::none();
        }

        // For footnotes, we only ever consume the text part of the link, not the label part (if any)
        let position = link_info.after_text_bracket();
        // If the marker is `![`, we don't want to include the `!`, so start from bracket
        let reference = FootnoteReference::new(label.to_string());
        Some(LinkResult::replace_with(
            arena.alloc(NodeData::CustomNode(Box::new(reference))),
            position,
        ))
    }
}
