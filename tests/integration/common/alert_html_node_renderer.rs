//! What the ported tests need of commonmark-java's `AlertHtmlNodeRenderer`, which the port leaves out.

use robusta_commonmark_java::{ext::gfm::alerts::Alert, node::Node};

use super::{
    html_renderer::{HtmlRenderer, line},
    nodes::as_custom,
};

pub fn render<'a>(renderer: &HtmlRenderer, node: &'a Node<'a>, html: &mut String) {
    if let Some(alert) = as_custom::<Alert>(node) {
        let css_class = alert.get_type().to_lowercase();
        let title = get_alert_title(alert.get_type());
        line(html);
        html.push_str(&format!(
            "<div class=\"markdown-alert markdown-alert-{css_class}\" data-alert-type=\"{css_class}\">\n\
             <p class=\"markdown-alert-title\">{title}</p>\n"
        ));
        renderer.render_children(node, html);
        html.push_str("</div>");
        line(html);
    }
}

fn get_alert_title(r#type: &str) -> &'static str {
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
        _ => unreachable!("Unknown alert type: {type}"),
    }
}
