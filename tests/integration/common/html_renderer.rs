//! What the ported tests need of commonmark-java's `HtmlRenderer`, which the port leaves out.

use indexmap::IndexMap;
use robusta_commonmark_java::node::{Image, Node, NodeData};

use super::nodes::get_children;

type CustomNodeRenderer = for<'a> fn(&HtmlRenderer, &'a Node<'a>, &mut String);
type AttributeProvider = for<'a> fn(&'a Node<'a>, &mut IndexMap<String, String>);

#[derive(Default)]
pub struct HtmlRenderer {
    pub percent_encode_urls: bool,
    pub custom_node_renderer: Option<CustomNodeRenderer>,
    pub image_attribute_provider: Option<AttributeProvider>,
}

impl HtmlRenderer {
    pub fn render<'a>(&self, node: &'a Node<'a>) -> String {
        let mut html = String::new();
        self.render_node(node, &mut html);
        html
    }

    pub fn render_node<'a>(&self, node: &'a Node<'a>, html: &mut String) {
        match node.data() {
            NodeData::Document(_) => self.render_children(node, html),
            NodeData::Heading(heading) => {
                line(html);
                html.push_str(&format!("<h{}>", heading.get_level()));
                self.render_children(node, html);
                html.push_str(&format!("</h{}>\n", heading.get_level()));
            }
            NodeData::Paragraph(_) => {
                let gramps = node.get_parent().and_then(Node::get_parent);
                if gramps.and_then(Node::as_list_block).is_some_and(|list| list.is_tight()) {
                    self.render_children(node, html);
                } else {
                    line(html);
                    self.render_element("p", node, html);
                    line(html);
                }
            }
            NodeData::BlockQuote(_) => self.render_container("blockquote", "", node, html),
            NodeData::BulletList(_) => self.render_container("ul", "", node, html),
            NodeData::OrderedList(list) => {
                let attributes = match list.get_marker_start_number() {
                    None | Some(1) => String::new(),
                    Some(start) => format!(" start=\"{start}\""),
                };
                self.render_container("ol", &attributes, node, html);
            }
            NodeData::ListItem(_) => {
                self.render_element("li", node, html);
                line(html);
            }
            NodeData::FencedCodeBlock(block) => {
                let info = block.get_info();
                let attributes = if info.is_empty() {
                    String::new()
                } else {
                    let language = info.split(' ').next().unwrap();
                    format!(" class=\"language-{}\"", escape_html(language))
                };
                render_code_block(&attributes, block.get_literal(), html);
            }
            NodeData::IndentedCodeBlock(block) => render_code_block("", block.get_literal(), html),
            NodeData::HtmlBlock(block) => {
                line(html);
                html.push_str(block.get_literal());
                line(html);
            }
            NodeData::ThematicBreak(_) => {
                line(html);
                html.push_str("<hr />\n");
            }
            NodeData::Link(link) => {
                let href = self.encode_url(link.get_destination());
                html.push_str(&format!("<a href=\"{href}\"{}>", title(link.get_title())));
                self.render_children(node, html);
                html.push_str("</a>");
            }
            NodeData::Image(image) => self.render_image(image, node, html),
            NodeData::Emphasis(_) => self.render_element("em", node, html),
            NodeData::StrongEmphasis(_) => self.render_element("strong", node, html),
            NodeData::Text(text) => html.push_str(&escape_html(text.get_literal())),
            NodeData::Code(code) => {
                html.push_str(&format!("<code>{}</code>", escape_html(code.get_literal())));
            }
            NodeData::HtmlInline(inline) => html.push_str(inline.get_literal()),
            NodeData::SoftLineBreak(_) => html.push('\n'),
            NodeData::HardLineBreak(_) => html.push_str("<br />\n"),
            NodeData::LinkReferenceDefinition(_) => {}
            NodeData::CustomBlock(_) | NodeData::CustomNode(_) => {
                if let Some(render) = self.custom_node_renderer {
                    render(self, node, html);
                }
            }
        }
    }

    pub fn render_children<'a>(&self, parent: &'a Node<'a>, html: &mut String) {
        for child in get_children(parent) {
            self.render_node(child, html);
        }
    }

    fn render_element<'a>(&self, tag: &str, node: &'a Node<'a>, html: &mut String) {
        html.push_str(&format!("<{tag}>"));
        self.render_children(node, html);
        html.push_str(&format!("</{tag}>"));
    }

    fn render_container<'a>(
        &self,
        tag: &str,
        attributes: &str,
        node: &'a Node<'a>,
        html: &mut String,
    ) {
        line(html);
        html.push_str(&format!("<{tag}{attributes}>\n"));
        self.render_children(node, html);
        line(html);
        html.push_str(&format!("</{tag}>\n"));
    }

    fn render_image<'a>(&self, image: &Image<'a>, node: &'a Node<'a>, html: &mut String) {
        let src = self.encode_url(image.get_destination());
        let mut alt = String::new();
        push_alt_text(node, &mut alt);
        let alt = escape_html(&alt);
        let title = title(image.get_title());
        html.push_str(&format!("<img src=\"{src}\" alt=\"{alt}\"{title}"));
        if let Some(set_attributes) = self.image_attribute_provider {
            let mut attributes = IndexMap::new();
            set_attributes(node, &mut attributes);
            for (name, value) in attributes {
                html.push_str(&format!(" {name}=\"{}\"", escape_html(&value)));
            }
        }
        html.push_str(" />");
    }

    fn encode_url(&self, url: &str) -> String {
        if self.percent_encode_urls {
            escape_html(&percent_encode_url(url))
        } else {
            escape_html(url)
        }
    }
}

pub fn line(html: &mut String) {
    if !html.is_empty() && !html.ends_with('\n') {
        html.push('\n');
    }
}

fn render_code_block(attributes: &str, literal: &str, html: &mut String) {
    line(html);
    html.push_str(&format!("<pre><code{attributes}>{}</code></pre>\n", escape_html(literal)));
}

fn title(title: Option<&str>) -> String {
    title.map_or_else(String::new, |title| format!(" title=\"{}\"", escape_html(title)))
}

fn push_alt_text<'a>(node: &'a Node<'a>, alt: &mut String) {
    match node.data() {
        NodeData::Text(text) => alt.push_str(text.get_literal()),
        NodeData::SoftLineBreak(_) | NodeData::HardLineBreak(_) => alt.push('\n'),
        _ => get_children(node).into_iter().for_each(|child| push_alt_text(child, alt)),
    }
}

fn escape_html(input: &str) -> String {
    input.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn percent_encode_url(url: &str) -> String {
    let mut encoded = String::new();
    for (i, c) in url.char_indices() {
        let is_encoded =
            || url.get(i + 1..i + 3).is_some_and(|hex| hex.bytes().all(|b| b.is_ascii_hexdigit()));
        if c.is_ascii_alphanumeric()
            || ":/?#@!$&'()*+,;=-._~".contains(c)
            || (c == '%' && is_encoded())
        {
            encoded.push(c);
        } else {
            for b in c.encode_utf8(&mut [0; 4]).bytes() {
                encoded.push_str(&format!("%{b:02X}"));
            }
        }
    }
    encoded
}
