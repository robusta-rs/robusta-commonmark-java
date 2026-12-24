use crate::{
    ext::{
        autolink::AutolinkExtension,
        footnotes::FootnotesExtension,
        gfm::{
            alerts::AlertsExtension, strikethrough::StrikethroughExtension, tables::TablesExtension,
        },
        task::list::items::TaskListItemsExtension,
    },
    parser::ParserExtension,
};

/// A preset for tables, strikethrough, autolinks, task lists, alerts and footnotes.
///
/// ```
/// use robusta_commonmark_java::{ext::github::GitHubExtensions, parser::Parser};
///
/// let extensions = GitHubExtensions::create();
/// let parser = Parser::builder().extensions(extensions.iter().map(|extension| &**extension)).build();
/// ```
pub struct GitHubExtensions;

impl GitHubExtensions {
    /// Creates the extensions with their default settings.
    pub fn create() -> Vec<Box<dyn ParserExtension>> {
        vec![
            Box::new(AutolinkExtension::create()),
            Box::new(FootnotesExtension::create()),
            Box::new(AlertsExtension::create()),
            Box::new(StrikethroughExtension::create()),
            Box::new(TablesExtension::create()),
            Box::new(TaskListItemsExtension::create()),
        ]
    }
}
