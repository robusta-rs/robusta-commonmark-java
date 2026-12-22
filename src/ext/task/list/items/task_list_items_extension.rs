use crate::{
    Extension,
    parser::{Builder, ParserExtension},
};

use super::internal::task_list_item_post_processor::TaskListItemPostProcessor;

/// Extension for adding task list items.
///
/// Create it with [`Self::create`] and then configure it on the parser builder ([`Builder::extensions`]).
pub struct TaskListItemsExtension(());

impl TaskListItemsExtension {
    pub fn create() -> Self {
        Self(())
    }
}

impl Extension for TaskListItemsExtension {}

impl ParserExtension for TaskListItemsExtension {
    fn extend(&self, parser_builder: Builder) -> Builder {
        parser_builder.post_processor(TaskListItemPostProcessor)
    }
}
