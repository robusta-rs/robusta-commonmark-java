//! What the ported tests need of commonmark-java's `TaskListItemHtmlNodeRenderer`, which the port leaves out.

use robusta_commonmark_java::{ext::task::list::items::TaskListItemMarker, node::Node};

use super::{html_renderer::HtmlRenderer, nodes::as_custom};

pub fn render<'a>(renderer: &HtmlRenderer, node: &'a Node<'a>, html: &mut String) {
    if let Some(marker) = as_custom::<TaskListItemMarker>(node) {
        let checked = if marker.is_checked() { " checked=\"\"" } else { "" };
        // Add a space after the input tag (as the next text node has been trimmed)
        html.push_str(&format!("<input type=\"checkbox\" disabled=\"\"{checked}> "));
        renderer.render_children(node, html);
    }
}
