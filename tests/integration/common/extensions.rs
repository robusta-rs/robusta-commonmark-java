use robusta_commonmark_java::{
    ext::{
        autolink::AutolinkExtension,
        footnotes::FootnotesExtension,
        front::matter::YamlFrontMatterExtension,
        gfm::{
            alerts::AlertsExtension, strikethrough::StrikethroughExtension, tables::TablesExtension,
        },
        image::attributes::ImageAttributesExtension,
        ins::InsExtension,
        task::list::items::TaskListItemsExtension,
    },
    node::Node,
    parser::{Builder, Parser},
};

use super::{
    alert_html_node_renderer, html_renderer::HtmlRenderer, image_attributes_attribute_provider,
    ins_html_node_renderer, strikethrough_html_node_renderer, table_html_node_renderer,
    task_list_item_html_node_renderer,
};

/// A parser builder with all extensions.
pub fn parser_builder() -> Builder {
    Parser::builder().extensions([
        &AutolinkExtension::create() as _,
        &FootnotesExtension::create() as _,
        &ImageAttributesExtension::create() as _,
        &InsExtension::create() as _,
        &AlertsExtension::create() as _,
        &StrikethroughExtension::create() as _,
        &TablesExtension::create() as _,
        &TaskListItemsExtension::create() as _,
        &YamlFrontMatterExtension::create() as _,
    ])
}

/// A renderer with all extensions.
pub fn renderer() -> HtmlRenderer {
    HtmlRenderer {
        percent_encode_urls: true,
        custom_node_renderer: Some(render_custom_node),
        image_attribute_provider: Some(image_attributes_attribute_provider::set_attributes),
    }
}

/// Each of these renders only the nodes of its own extension.
fn render_custom_node<'a>(renderer: &HtmlRenderer, node: &'a Node<'a>, html: &mut String) {
    alert_html_node_renderer::render(renderer, node, html);
    ins_html_node_renderer::render(renderer, node, html);
    strikethrough_html_node_renderer::render(renderer, node, html);
    table_html_node_renderer::render(renderer, node, html);
    task_list_item_html_node_renderer::render(renderer, node, html);
}
