use std::cell::Cell;

use crate::Arena;

use super::{Node, Visitor};

/// A fenced code block, e.g.:
///
/// ````markdown
/// ```
/// foo
/// bar
/// ```
/// ````
///
/// See <https://spec.commonmark.org/0.31.2/#fenced-code-blocks>.
#[derive(Default)]
pub struct FencedCodeBlock<'a> {
    fence_character: Cell<Option<&'a str>>,
    opening_fence_length: Cell<Option<usize>>,
    closing_fence_length: Cell<Option<usize>>,
    fence_indent: Cell<usize>,

    info: Cell<&'a str>,
    literal: Cell<&'a str>,
}

impl<'a> FencedCodeBlock<'a> {
    pub(crate) fn accept<V: Visitor<'a> + ?Sized>(&'a self, node: &'a Node<'a>, visitor: &mut V) {
        visitor.visit_fenced_code_block(node, self);
    }

    /// The fence character that was used, e.g. `` ` `` or `~`, if available.
    pub fn get_fence_character(&self) -> Option<&'a str> {
        self.fence_character.get()
    }

    pub fn set_fence_character(&self, fence_character: Option<&'a str>) {
        self.fence_character.set(fence_character);
    }

    /// The length of the opening fence (how many of [`Self::get_fence_character`] were used to start the code block) if
    /// available.
    pub fn get_opening_fence_length(&self) -> Option<usize> {
        self.opening_fence_length.get()
    }

    /// # Panics
    ///
    /// If the length is less than 3 or greater than the closing fence's.
    pub fn set_opening_fence_length(&self, opening_fence_length: Option<usize>) {
        assert!(
            opening_fence_length.is_none_or(|length| length >= 3),
            "openingFenceLength needs to be >= 3"
        );
        Self::check_fence_lengths(opening_fence_length, self.closing_fence_length.get());
        self.opening_fence_length.set(opening_fence_length);
    }

    /// The length of the closing fence (how many of [`Self::get_fence_character`] were used to end the code block) if
    /// available.
    pub fn get_closing_fence_length(&self) -> Option<usize> {
        self.closing_fence_length.get()
    }

    /// # Panics
    ///
    /// If the length is less than 3 or less than the opening fence's.
    pub fn set_closing_fence_length(&self, closing_fence_length: Option<usize>) {
        assert!(
            closing_fence_length.is_none_or(|length| length >= 3),
            "closingFenceLength needs to be >= 3"
        );
        Self::check_fence_lengths(self.opening_fence_length.get(), closing_fence_length);
        self.closing_fence_length.set(closing_fence_length);
    }

    pub fn get_fence_indent(&self) -> usize {
        self.fence_indent.get()
    }

    pub fn set_fence_indent(&self, fence_indent: usize) {
        self.fence_indent.set(fence_indent);
    }

    /// See <http://spec.commonmark.org/0.31.2/#info-string>.
    pub fn get_info(&self) -> &'a str {
        self.info.get()
    }

    pub fn set_info(&self, info: &'a str) {
        self.info.set(info);
    }

    pub fn get_literal(&self) -> &'a str {
        self.literal.get()
    }

    pub fn set_literal(&self, literal: &'a str) {
        self.literal.set(literal);
    }

    #[deprecated(note = "use `get_fence_character` instead")]
    pub fn get_fence_char(&self) -> char {
        self.fence_character.get().and_then(|character| character.chars().next()).unwrap_or('\0')
    }

    #[deprecated(note = "use `set_fence_character` instead")]
    pub fn set_fence_char(&self, arena: &'a Arena<'a>, fence_char: char) {
        self.fence_character
            .set((fence_char != '\0').then(|| arena.alloc_str(fence_char.to_string())));
    }

    #[deprecated(note = "use `get_opening_fence_length` instead")]
    pub fn get_fence_length(&self) -> usize {
        self.opening_fence_length.get().unwrap_or(0)
    }

    #[deprecated(note = "use `set_opening_fence_length` instead")]
    pub fn set_fence_length(&self, fence_length: usize) {
        self.opening_fence_length.set((fence_length != 0).then_some(fence_length));
    }

    fn check_fence_lengths(
        opening_fence_length: Option<usize>,
        closing_fence_length: Option<usize>,
    ) {
        if let (Some(opening), Some(closing)) = (opening_fence_length, closing_fence_length) {
            assert!(
                closing >= opening,
                "fence lengths required to be: closingFenceLength >= openingFenceLength"
            );
        }
    }
}
