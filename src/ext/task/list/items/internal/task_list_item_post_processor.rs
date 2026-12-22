use std::sync::LazyLock;

use regex::Regex;

use crate::{
    Arena,
    ext::task::list::items::TaskListItemMarker,
    node::{AbstractVisitor, ListItem, Node, NodeData},
    parser::PostProcessor,
};

// `\s` and `.` as Java matches them: `\s` is ASCII, and `.` is no line terminator
static REGEX_TASK_LIST_ITEM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\[([xX \t\n\x0B\x0C\r])\][ \t\n\x0B\x0C\r]+([^\n\r\x{85}\x{2028}\x{2029}]*)$")
        .expect("valid pattern")
});

pub struct TaskListItemPostProcessor;

impl PostProcessor for TaskListItemPostProcessor {
    fn process<'a>(&self, arena: &'a Arena<'a>, node: &'a Node<'a>) -> &'a Node<'a> {
        let mut visitor = TaskListItemVisitor { arena };
        node.accept(&mut visitor);
        node
    }
}

struct TaskListItemVisitor<'a> {
    arena: &'a Arena<'a>,
}

impl<'a> AbstractVisitor<'a> for TaskListItemVisitor<'a> {
    fn visit_list_item(&mut self, node: &'a Node<'a>, _list_item: &'a ListItem) {
        if let Some(child) = node.get_first_child()
            && child.as_paragraph().is_some()
            && let Some(text_node) = child.get_first_child().and_then(Node::as_text)
            && let Some(captures) = REGEX_TASK_LIST_ITEM.captures(text_node.get_literal())
        {
            let (_, [checked, text]) = captures.extract();
            let is_checked = checked == "X" || checked == "x";

            // Add the task list item marker node as the first child of the list item.
            let marker = TaskListItemMarker::new(is_checked);
            node.prepend_child(self.arena.alloc(NodeData::CustomNode(Box::new(marker))));

            // Parse the node using the input after the task marker (in other words, group 2 from the matcher).
            // (Note that the string has been trimmed, so we should add a space between the TaskListItemMarker and the
            // text that follows it when we come to render it).
            text_node.set_literal(text);
        }
        self.visit_children(node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regex_matches_as_in_java() {
        assert!(REGEX_TASK_LIST_ITEM.is_match("[\n]\u{B}\rfoo\tbar"));
        assert!(!REGEX_TASK_LIST_ITEM.is_match("[\u{A0}] foo"));
        assert!(!REGEX_TASK_LIST_ITEM.is_match("[x]\u{A0}foo"));
        for line_terminator in ['\n', '\r', '\u{85}', '\u{2028}', '\u{2029}'] {
            assert!(!REGEX_TASK_LIST_ITEM.is_match(&format!("[x] foo{line_terminator}")));
        }
    }
}
