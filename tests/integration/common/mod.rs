pub mod alert_html_node_renderer;
pub mod example_reader;
pub mod extensions;
pub mod html_renderer;
pub mod image_attributes_attribute_provider;
pub mod ins_html_node_renderer;
pub mod nodes;
pub mod source_span_renderer;
pub mod strikethrough_html_node_renderer;
pub mod table_html_node_renderer;
pub mod task_list_item_html_node_renderer;
pub mod tree_dump;
pub mod yaml_front_matter_test_case;

use std::{fs, path::Path};

use robusta_commonmark_java::{Arena, parser::Parser};

use html_renderer::HtmlRenderer;

pub fn read_fixture(name: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name))
        .unwrap()
}

/// What `CoreRenderingTestCase` renders with.
pub fn render(source: &str) -> String {
    let arena = Arena::new();
    HtmlRenderer::default().render(Parser::builder().build().parse(&arena, source))
}

#[track_caller]
pub fn assert_rendering(source: &str, expected: &str) {
    assert_eq!(render(source), expected, "{source:?}");
}
