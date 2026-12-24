use std::any::TypeId;

use crate::{
    Arena,
    node::{Image, Link, LinkReferenceDefinition, Node},
    parser::{
        InlineParserContext,
        beta::{LinkInfo, LinkProcessor, LinkResult, Scanner},
    },
};

pub struct CoreLinkProcessor;

impl LinkProcessor for CoreLinkProcessor {
    fn process<'a>(
        &self,
        link_info: &dyn LinkInfo<'a>,
        scanner: &mut Scanner<'a>,
        context: &dyn InlineParserContext<'a>,
    ) -> Option<LinkResult<'a>> {
        let arena = context.arena();
        if let Some(destination) = link_info.destination() {
            // Inline link
            return Some(Self::process(arena, link_info, scanner, destination, link_info.title()));
        }

        let label = link_info.label();
        let r#ref =
            label.filter(|label| !label.is_empty()).unwrap_or_else(|| link_info.text(scanner));
        let def = context
            .get_definition(TypeId::of::<LinkReferenceDefinition>(), r#ref)
            .and_then(Node::as_link_reference_definition);
        if let Some(def) = def {
            // Reference link
            let (destination, title) = (def.get_destination(), def.get_title());
            return Some(Self::process(arena, link_info, scanner, destination, title));
        }
        LinkResult::none()
    }
}

impl CoreLinkProcessor {
    fn process<'a>(
        arena: &'a Arena<'a>,
        link_info: &dyn LinkInfo<'a>,
        scanner: &Scanner<'a>,
        destination: &'a str,
        title: Option<&'a str>,
    ) -> LinkResult<'a> {
        let marker = link_info.marker().and_then(Node::as_text);
        if marker.is_some_and(|marker| marker.get_literal() == "!") {
            let image = arena.alloc(Image::new(destination, title));
            return LinkResult::wrap_text_in(image, scanner.position()).include_marker();
        }
        LinkResult::wrap_text_in(arena.alloc(Link::new(destination, title)), scanner.position())
    }
}
