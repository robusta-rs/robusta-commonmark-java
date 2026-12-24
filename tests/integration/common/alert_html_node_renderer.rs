//! What the ported tests need of commonmark-java's `AlertHtmlNodeRenderer`, which the port leaves out.

use robusta_commonmark_java::{
    ext::gfm::alerts::{Alert, AlertTitle},
    node::Node,
};

use super::{
    html_renderer::{HtmlRenderer, line},
    nodes::as_custom,
};

pub fn render<'a>(renderer: &HtmlRenderer, node: &'a Node<'a>, html: &mut String) {
    if let Some(alert) = as_custom::<Alert>(node) {
        let css_class = alert.get_type().to_lowercase();
        line(html);
        html.push_str(&format!(
            "<div class=\"markdown-alert markdown-alert-{css_class}\" data-alert-type=\"{css_class}\">\n\
             <p class=\"markdown-alert-title\">"
        ));
        let title = node.get_first_child().filter(|first| as_custom::<AlertTitle>(first).is_some());
        if let Some(title) = title {
            renderer.render_children(title, html);
        } else {
            html.push_str(get_default_title(alert.get_type()));
        }
        html.push_str("</p>\n");
        // This skips the title, which has no renderer
        renderer.render_children(node, html);
        html.push_str("</div>");
        line(html);
    }
}

fn get_default_title(r#type: &str) -> &'static str {
    match r#type {
        "NOTE" => "Note",
        "TIP" => "Tip",
        "IMPORTANT" => "Important",
        "WARNING" => "Warning",
        "CAUTION" => "Caution",
        // The custom types of `alerts_test.rs`
        "INFO" => "Information",
        "SUCCESS" => "Success!",
        "DANGER" => "Danger!",
        "BUG" => "Known Bug",
        _ => unreachable!("Unknown alert type: {type}"),
    }
}
