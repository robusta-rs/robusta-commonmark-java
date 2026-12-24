//! Prints a node tree as `tools/oracle/tree_dump/TreeDump.java` prints commonmark-java's.

use std::fmt::{self, Write};

use robusta_commonmark_java::{
    ext::gfm::{
        alerts::Alert,
        strikethrough::Strikethrough,
        tables::{Alignment, TableBlock, TableBody, TableCell, TableHead, TableRow},
    },
    node::{Delimited, Node, NodeData},
};

use super::nodes::{as_custom, get_children};

pub fn dump<'a>(node: &'a Node<'a>, depth: usize, sb: &mut String) {
    write!(sb, "{:indent$}", "", indent = depth * 2).unwrap();
    dump_data(node, sb);
    if !node.get_source_spans().is_empty() {
        sb.push_str(" @");
        for span in node.get_source_spans().iter() {
            let (line, column) = (span.get_line_index(), span.get_column_index());
            let (input, length) = (span.get_input_index(), span.get_length());
            write!(sb, " {line}:{column}/{input}+{length}").unwrap();
        }
    }
    sb.push('\n');
    for child in get_children(node) {
        dump(child, depth + 1, sb);
    }
}

fn dump_data<'a>(node: &'a Node<'a>, sb: &mut String) {
    match node.data() {
        NodeData::BlockQuote(_) => write!(sb, "BlockQuote"),
        NodeData::BulletList(list) => write!(
            sb,
            "BulletList tight={} marker={}",
            list.list_block.is_tight(),
            quote(list.get_marker())
        ),
        NodeData::Code(code) => write!(sb, "Code literal={}", quote(Some(code.get_literal()))),
        NodeData::Document(_) => write!(sb, "Document"),
        NodeData::Emphasis(emphasis) => write!(
            sb,
            "Emphasis openingDelimiter={} closingDelimiter={}",
            quote(emphasis.get_opening_delimiter()),
            quote(emphasis.get_closing_delimiter())
        ),
        NodeData::FencedCodeBlock(block) => write!(
            sb,
            "FencedCodeBlock fenceCharacter={} openingFenceLength={} closingFenceLength={} fenceIndent={} info={} literal={}",
            quote(block.get_fence_character()),
            or_null(block.get_opening_fence_length()),
            or_null(block.get_closing_fence_length()),
            block.get_fence_indent(),
            quote(Some(block.get_info())),
            quote(Some(block.get_literal()))
        ),
        NodeData::HardLineBreak(_) => write!(sb, "HardLineBreak"),
        NodeData::Heading(heading) => write!(sb, "Heading level={}", heading.get_level()),
        NodeData::ThematicBreak(thematic_break) => {
            write!(sb, "ThematicBreak literal={}", quote(thematic_break.get_literal()))
        }
        NodeData::HtmlInline(html) => {
            write!(sb, "HtmlInline literal={}", quote(Some(html.get_literal())))
        }
        NodeData::HtmlBlock(html) => {
            write!(sb, "HtmlBlock literal={}", quote(Some(html.get_literal())))
        }
        NodeData::Image(image) => write!(
            sb,
            "Image destination={} title={}",
            quote(Some(image.get_destination())),
            quote(image.get_title())
        ),
        NodeData::IndentedCodeBlock(block) => {
            write!(sb, "IndentedCodeBlock literal={}", quote(Some(block.get_literal())))
        }
        NodeData::Link(link) => write!(
            sb,
            "Link destination={} title={}",
            quote(Some(link.get_destination())),
            quote(link.get_title())
        ),
        NodeData::ListItem(item) => write!(
            sb,
            "ListItem markerIndent={} contentIndent={}",
            or_null(item.get_marker_indent()),
            or_null(item.get_content_indent())
        ),
        NodeData::OrderedList(list) => write!(
            sb,
            "OrderedList tight={} markerStartNumber={} markerDelimiter={}",
            list.list_block.is_tight(),
            or_null(list.get_marker_start_number()),
            quote(list.get_marker_delimiter())
        ),
        NodeData::Paragraph(_) => write!(sb, "Paragraph"),
        NodeData::SoftLineBreak(_) => write!(sb, "SoftLineBreak"),
        NodeData::StrongEmphasis(emphasis) => write!(
            sb,
            "StrongEmphasis openingDelimiter={} closingDelimiter={}",
            quote(emphasis.get_opening_delimiter()),
            quote(emphasis.get_closing_delimiter())
        ),
        NodeData::Text(text) => write!(sb, "Text literal={}", quote(Some(text.get_literal()))),
        NodeData::LinkReferenceDefinition(definition) => write!(
            sb,
            "LinkReferenceDefinition label={} destination={} title={}",
            quote(Some(definition.get_label())),
            quote(Some(definition.get_destination())),
            quote(definition.get_title())
        ),
        NodeData::CustomBlock(_) | NodeData::CustomNode(_) => dump_custom_data(node, sb),
    }
    .unwrap();
}

fn dump_custom_data<'a>(node: &'a Node<'a>, sb: &mut String) -> fmt::Result {
    if let Some(alert) = as_custom::<Alert>(node) {
        write!(sb, "Alert type={}", quote(Some(alert.get_type())))
    } else if let Some(strikethrough) = as_custom::<Strikethrough>(node) {
        write!(
            sb,
            "Strikethrough openingDelimiter={} closingDelimiter={}",
            quote(strikethrough.get_opening_delimiter()),
            quote(strikethrough.get_closing_delimiter())
        )
    } else if as_custom::<TableBlock>(node).is_some() {
        write!(sb, "TableBlock")
    } else if as_custom::<TableHead>(node).is_some() {
        write!(sb, "TableHead")
    } else if as_custom::<TableBody>(node).is_some() {
        write!(sb, "TableBody")
    } else if as_custom::<TableRow>(node).is_some() {
        write!(sb, "TableRow")
    } else if let Some(cell) = as_custom::<TableCell>(node) {
        let alignment = match cell.get_alignment() {
            Some(Alignment::Left) => "LEFT",
            Some(Alignment::Center) => "CENTER",
            Some(Alignment::Right) => "RIGHT",
            None => "null",
        };
        let (header, width) = (cell.is_header(), cell.get_width());
        write!(sb, "TableCell header={header} alignment={alignment} width={width}")
    } else {
        unreachable!("not a node of a ported extension")
    }
}

fn or_null(value: Option<usize>) -> String {
    value.map_or_else(|| "null".to_string(), |value| value.to_string())
}

fn quote(s: Option<&str>) -> String {
    let Some(s) = s else { return "null".to_string() };
    let escaped = s
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t");
    format!("\"{escaped}\"")
}
