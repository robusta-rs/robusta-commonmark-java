use robusta_commonmark_java::{
    Arena,
    ext::{
        autolink::AutolinkExtension,
        footnotes::{FootnoteReference, FootnotesExtension},
        gfm::{
            alerts::AlertsExtension, strikethrough::StrikethroughExtension, tables::TablesExtension,
        },
        github::GitHubExtensions,
        task::list::items::TaskListItemsExtension,
    },
    node::Node,
    parser::{Parser, ParserExtension},
};

use crate::common::{
    extensions,
    nodes::{as_custom, find},
};

#[test]
fn renders_the_six_bundled_features_together() {
    let markdown = "\
| column |
| ------ |
| ~~old~~ |

- [x] See https://example.com

> [!NOTE]
> See the note[^one].

[^one]: A footnote.
";
    let manual: Vec<Box<dyn ParserExtension>> = vec![
        Box::new(AutolinkExtension::create()),
        Box::new(FootnotesExtension::create()),
        Box::new(AlertsExtension::create()),
        Box::new(StrikethroughExtension::create()),
        Box::new(TablesExtension::create()),
        Box::new(TaskListItemsExtension::create()),
    ];
    let arena = Arena::new();
    let document = parse(&arena, markdown, &GitHubExtensions::create());
    let html = extensions::renderer().render(document);
    assert_eq!(html, extensions::renderer().render(parse(&arena, markdown, &manual)));
    for feature in [
        "<th>column</th>",
        "<del>old</del>",
        "type=\"checkbox\"",
        "<a href=\"https://example.com\">",
        "markdown-alert-note",
    ] {
        assert!(html.contains(feature), "{feature}");
    }
    assert!(find(document, as_custom::<FootnoteReference>).is_some());
}

#[test]
fn preserves_core_rendering_for_other_extensions() {
    let markdown = "\
---
title: example
---

# Heading

++insert++ ![text](/img.png){width=6}
";
    let arena = Arena::new();
    let renderer = extensions::renderer();
    assert_eq!(
        renderer.render(parse(&arena, markdown, &[])),
        renderer.render(parse(&arena, markdown, &GitHubExtensions::create()))
    );
}

fn parse<'a>(
    arena: &'a Arena<'a>,
    markdown: &'a str,
    extensions: &[Box<dyn ParserExtension>],
) -> &'a Node<'a> {
    let extensions = extensions.iter().map(|extension| &**extension);
    Parser::builder().extensions(extensions).build().parse(arena, markdown)
}
