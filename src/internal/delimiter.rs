use std::{
    cell::{Cell, RefCell},
    ptr,
};

use crate::{node::Node, parser::delimiter::DelimiterRun};

/// Delimiter (emphasis, strong emphasis or custom emphasis).
pub struct Delimiter<'a> {
    pub characters: RefCell<Vec<&'a Node<'a>>>,
    pub delimiter_char: char,
    original_length: usize,

    // Can open emphasis, see spec.
    can_open: bool,

    // Can close emphasis, see spec.
    can_close: bool,

    pub previous: Cell<Option<&'a Delimiter<'a>>>,
    pub next: Cell<Option<&'a Delimiter<'a>>>,
}

/// Delimiters are equal by identity, as in Java.
impl PartialEq for Delimiter<'_> {
    fn eq(&self, other: &Self) -> bool {
        ptr::eq(self, other)
    }
}

impl<'a> Delimiter<'a> {
    pub fn new(
        characters: Vec<&'a Node<'a>>,
        delimiter_char: char,
        can_open: bool,
        can_close: bool,
        previous: Option<&'a Delimiter<'a>>,
    ) -> Self {
        Self {
            original_length: characters.len(),
            characters: RefCell::new(characters),
            delimiter_char,
            can_open,
            can_close,
            previous: Cell::new(previous),
            next: Cell::new(None),
        }
    }
}

impl<'a> DelimiterRun<'a> for Delimiter<'a> {
    fn can_open(&self) -> bool {
        self.can_open
    }

    fn can_close(&self) -> bool {
        self.can_close
    }

    fn length(&self) -> usize {
        self.characters.borrow().len()
    }

    fn original_length(&self) -> usize {
        self.original_length
    }

    fn get_opener(&self) -> &'a Node<'a> {
        self.characters.borrow()[self.length() - 1]
    }

    fn get_closer(&self) -> &'a Node<'a> {
        self.characters.borrow()[0]
    }

    fn get_openers(&self, length: usize) -> Vec<&'a Node<'a>> {
        assert!(
            length >= 1 && length <= self.length(),
            "length must be between 1 and {}, was {length}",
            self.length()
        );

        self.characters.borrow()[self.length() - length..].to_vec()
    }

    fn get_closers(&self, length: usize) -> Vec<&'a Node<'a>> {
        assert!(
            length >= 1 && length <= self.length(),
            "length must be between 1 and {}, was {length}",
            self.length()
        );

        self.characters.borrow()[..length].to_vec()
    }
}
