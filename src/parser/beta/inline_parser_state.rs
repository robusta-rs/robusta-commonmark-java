use crate::Arena;

use super::Scanner;

pub trait InlineParserState<'a> {
    /// The arena to create nodes in.
    fn arena(&self) -> &'a Arena<'a>;

    /// Return a scanner for the input for the current position (on the trigger character that the inline parser was
    /// added for).
    ///
    /// Note that this always returns the same instance, if you want to backtrack you need to use [`Scanner::position`]
    /// and [`Scanner::set_position`].
    fn scanner(&mut self) -> &mut Scanner<'a>;
}
