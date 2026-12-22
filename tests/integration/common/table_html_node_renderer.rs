//! What the ported tests need of commonmark-java's `TableHtmlNodeRenderer`, which the port leaves out.

use robusta_commonmark_java::{
    ext::gfm::tables::{Alignment, TableBlock, TableBody, TableCell, TableHead, TableRow},
    node::Node,
};

use super::{
    html_renderer::{HtmlRenderer, line},
    nodes::as_custom,
};

pub fn render<'a>(renderer: &HtmlRenderer, node: &'a Node<'a>, html: &mut String) {
    if as_custom::<TableBlock>(node).is_some() {
        render_tag("table", "", renderer, node, html);
    } else if as_custom::<TableHead>(node).is_some() {
        render_tag("thead", "", renderer, node, html);
    } else if as_custom::<TableBody>(node).is_some() {
        render_tag("tbody", "", renderer, node, html);
    } else if as_custom::<TableRow>(node).is_some() {
        render_tag("tr", "", renderer, node, html);
    } else if let Some(cell) = as_custom::<TableCell>(node) {
        let align = match cell.get_alignment() {
            Some(Alignment::Left) => " align=\"left\"",
            Some(Alignment::Center) => " align=\"center\"",
            Some(Alignment::Right) => " align=\"right\"",
            None => "",
        };
        render_tag(if cell.is_header() { "th" } else { "td" }, align, renderer, node, html);
    }
}

fn render_tag<'a>(
    tag: &str,
    attributes: &str,
    renderer: &HtmlRenderer,
    node: &'a Node<'a>,
    html: &mut String,
) {
    line(html);
    html.push_str(&format!("<{tag}{attributes}>"));
    renderer.render_children(node, html);
    html.push_str(&format!("</{tag}>"));
    line(html);
}
