use crate::node::CustomNode;

/// A marker node indicating that a list item contains a task.
pub struct TaskListItemMarker {
    checked: bool,
}

impl TaskListItemMarker {
    pub fn new(checked: bool) -> Self {
        Self { checked }
    }

    pub fn is_checked(&self) -> bool {
        self.checked
    }
}

impl CustomNode for TaskListItemMarker {}
