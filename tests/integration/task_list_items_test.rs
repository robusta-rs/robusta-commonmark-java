use robusta_commonmark_java::{
    Arena, ext::task::list::items::TaskListItemsExtension, parser::Parser,
};

use crate::common::{html_renderer::HtmlRenderer, task_list_item_html_node_renderer};

const HTML_CHECKED: &str = "<input type=\"checkbox\" disabled=\"\" checked=\"\">";
const HTML_UNCHECKED: &str = "<input type=\"checkbox\" disabled=\"\">";

#[test]
fn base_case() {
    assert_rendering(
        "- [x] this is *done*\n",
        &format!("<ul>\n<li>{HTML_CHECKED} this is <em>done</em></li>\n</ul>\n"),
    );
    assert_rendering(
        "- [ ] do this\n",
        &format!("<ul>\n<li>{HTML_UNCHECKED} do this</li>\n</ul>\n"),
    );
    assert_rendering(
        "- [x] foo\n  - [ ] bar\n  - [x] baz\n- [ ] bim",
        &format!(
            "<ul>\n<li>{HTML_CHECKED} foo\n<ul>\n<li>{HTML_UNCHECKED} bar</li>\n\
             <li>{HTML_CHECKED} baz</li>\n</ul>\n</li>\n<li>{HTML_UNCHECKED} bim</li>\n\
             </ul>\n"
        ),
    );
    assert_rendering(
        "*   [ ]   do this\n*   [ ]   and this",
        &format!(
            "<ul>\n<li>{HTML_UNCHECKED} do this</li>\n<li>{HTML_UNCHECKED} and this</li>\n</ul>\n"
        ),
    );
    assert_rendering(
        "+ [x] one\n  - [ ] two\n    * [x] three\n",
        &format!(
            "<ul>\n<li>{HTML_CHECKED} one\n<ul>\n<li>{HTML_UNCHECKED} two\n<ul>\n\
             <li>{HTML_CHECKED} three</li>\n</ul>\n</li>\n</ul>\n</li>\n</ul>\n"
        ),
    );
    assert_rendering(
        "TODO list\n---------\n- [ ] first task\n- [x] second task\n- [ ] third task\n\nLet me know when you are finished",
        &format!(
            "<h2>TODO list</h2>\n<ul>\n<li>{HTML_UNCHECKED} first task</li>\n\
             <li>{HTML_CHECKED} second task</li>\n<li>{HTML_UNCHECKED} third task</li>\n\
             </ul>\n<p>Let me know when you are finished</p>\n"
        ),
    );
}

#[test]
fn not_list_item() {
    assert_rendering("[x] this is not a task\n", "<p>[x] this is not a task</p>\n");
    assert_rendering(" [ ] this is not a task either\n", "<p>[ ] this is not a task either</p>\n");
}

#[test]
fn not_valid_task_format() {
    assert_rendering("- [x]no space\n", "<ul>\n<li>[x]no space</li>\n</ul>\n");
    assert_rendering(
        "- [O] is not a _task_\n",
        "<ul>\n<li>[O] is not a <em>task</em></li>\n</ul>\n",
    );
    assert_rendering("* [] neither is this\n", "<ul>\n<li>[] neither is this</li>\n</ul>\n");
    assert_rendering(
        "* [  ] nor this\n* [XX] nor this\n",
        "<ul>\n<li>[  ] nor this</li>\n<li>[XX] nor this</li>\n</ul>\n",
    );
    assert_rendering("+ [x]] is not a task\n", "<ul>\n<li>[x]] is not a task</li>\n</ul>\n");
    assert_rendering("- [x isn't\n", "<ul>\n<li>[x isn't</li>\n</ul>\n");
    assert_rendering("- [[x is not\n", "<ul>\n<li>[[x is not</li>\n</ul>\n");
    assert_rendering("- x] nope\n", "<ul>\n<li>x] nope</li>\n</ul>\n");
    assert_rendering("- x]] no way\n", "<ul>\n<li>x]] no way</li>\n</ul>\n");
    assert_rendering("+ (x) sorry no\n", "<ul>\n<li>(x) sorry no</li>\n</ul>\n");
    assert_rendering("+ {x} sorry not sorry\n", "<ul>\n<li>{x} sorry not sorry</li>\n</ul>\n");
    assert_rendering("+ [[x]] nooo\n", "<ul>\n<li>[[x]] nooo</li>\n</ul>\n");
    assert_rendering(
        "+ text before [x] is not a task\n",
        "<ul>\n<li>text before [x] is not a task</li>\n</ul>\n",
    );
    assert_rendering("* [x]  \n* [ ]  \n", "<ul>\n<li>[x]</li>\n<li>[ ]</li>\n</ul>\n");
}

#[track_caller]
fn assert_rendering(source: &str, expected: &str) {
    let arena = Arena::new();
    let parser = Parser::builder().extensions([&TaskListItemsExtension::create() as _]).build();
    let renderer = HtmlRenderer {
        custom_node_renderer: Some(task_list_item_html_node_renderer::render),
        ..HtmlRenderer::default()
    };
    let html = renderer.render(parser.parse(&arena, source));
    assert_eq!(html, expected, "{source:?}");
}
