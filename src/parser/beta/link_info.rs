use crate::node::Node;

use super::{Position, Scanner};

/// A parsed link/image. There are different types of links.
///
/// Inline links:
///
/// ```markdown
/// [text](destination)
/// [text](destination "title")
/// ```
///
/// Reference links, which have different subtypes. Full:
///
/// ```markdown
/// [text][label]
/// ```
///
/// Collapsed (label is `""`):
///
/// ```markdown
/// [text][]
/// ```
///
/// Shortcut (label is `None`):
///
/// ```markdown
/// [text]
/// ```
///
/// Images use the same syntax as links but with a `!` [`Self::marker`] front, e.g. `![text](destination)`.
pub trait LinkInfo<'a> {
    /// The [`Text`](crate::node::Text) node of the marker if present. A marker is e.g. `!` for an image, or a custom
    /// marker as specified in [`Builder::link_marker`](crate::parser::Builder::link_marker).
    fn marker(&self) -> Option<&'a Node<'a>>;

    /// The [`Text`](crate::node::Text) node of the opening bracket `[`.
    fn opening_bracket(&self) -> &'a Node<'a>;

    /// The text between the first brackets, e.g. `foo` in `[foo][bar]`.
    ///
    /// Call this during link processing with the scanner passed to
    /// [`LinkProcessor::process`](super::LinkProcessor::process). The text is extracted without changing the scanner's
    /// position.
    fn text(&self, scanner: &Scanner<'a>) -> &str;

    /// The label, or `None` for inline links or for shortcut links (in which case [`Self::text`] should be used as the
    /// label).
    fn label(&self) -> Option<&str>;

    /// The destination if available, e.g. in `[foo](destination)`
    fn destination(&self) -> Option<&'a str>;

    /// The title if available, e.g. in `[foo](destination "title")`
    fn title(&self) -> Option<&'a str>;

    /// The position after the closing text bracket, e.g.:
    ///
    /// ```markdown
    /// [foo][bar]
    ///      ^
    /// ```
    fn after_text_bracket(&self) -> Position;
}
