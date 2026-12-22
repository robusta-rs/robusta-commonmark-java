//! What the ported tests need of commonmark-java's `InsHtmlNodeRenderer`, which the port leaves out.

use robusta_commonmark_java::{ext::ins::Ins, node::Node};

use super::{html_renderer::HtmlRenderer, nodes::as_custom};

pub fn render<'a>(renderer: &HtmlRenderer, node: &'a Node<'a>, html: &mut String) {
    if as_custom::<Ins>(node).is_some() {
        html.push_str("<ins>");
        renderer.render_children(node, html);
        html.push_str("</ins>");
    }
}
