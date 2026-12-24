use super::{Node, Visitor};

/// A hard line break, e.g.:
///
/// ```markdown
/// line\
/// break
/// ```
///
/// See <https://spec.commonmark.org/0.31.2/#hard-line-breaks>.
#[derive(Default)]
pub struct HardLineBreak;

impl HardLineBreak {
    pub(crate) fn accept<'a, V: Visitor<'a> + ?Sized>(
        &'a self,
        node: &'a Node<'a>,
        visitor: &mut V,
    ) {
        visitor.visit_hard_line_break(node, self);
    }
}
