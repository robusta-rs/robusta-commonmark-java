//! Tests to ensure all extensions work well together.

use robusta_commonmark_java::Arena;

use crate::common::extensions;

#[test]
fn image_attributes() {
    assert_rendering(
        "![text](/url.png){height=5 width=6}",
        "<p><img src=\"/url.png\" alt=\"text\" height=\"5\" width=\"6\" /></p>\n",
    );
}

#[test]
fn task_list_items() {
    assert_rendering(
        "- [ ] task to do\n- [x] task done\n",
        "<ul>\n<li><input type=\"checkbox\" disabled=\"\"> task to do</li>\n\
         <li><input type=\"checkbox\" disabled=\"\" checked=\"\"> task done</li>\n</ul>\n",
    );
}

#[track_caller]
fn assert_rendering(source: &str, expected: &str) {
    let arena = Arena::new();
    let parser = extensions::parser_builder().build();
    let html = extensions::renderer().render(parser.parse(&arena, source));
    assert_eq!(html, expected, "{source:?}");
}
