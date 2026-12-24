use crate::node::CustomNode;

/// Inline content container for the optional custom title of an [`Alert`](super::Alert).
///
/// When present, an `AlertTitle` is always the first child of an [`Alert`](super::Alert). Its own children are the
/// parsed inline nodes of the title (i.e., the text after the `[!TYPE]` marker on the same line). For example, in
///
/// ```markdown
/// > [!NOTE] Custom _title_
/// > Body text
/// ```
///
/// the `AlertTitle` contains a [`Text`](crate::node::Text) node (`"Custom "`) followed by an
/// [`Emphasis`](crate::node::Emphasis) node wrapping `"title"`.
///
/// See [`Builder::allow_custom_titles`](super::Builder::allow_custom_titles).
pub struct AlertTitle;

impl CustomNode for AlertTitle {}
