use super::CharMatcher;

/// Char matcher that can match ASCII characters efficiently.
#[derive(Clone, Copy)]
pub struct AsciiMatcher {
    /// One bit for each ASCII character.
    set: u128,
}

impl CharMatcher for AsciiMatcher {
    fn matches(&self, c: char) -> bool {
        c.is_ascii() && self.set & (1 << c as u32) != 0
    }
}

impl AsciiMatcher {
    /// A builder that starts with the characters of this matcher.
    pub const fn new_builder(&self) -> Builder {
        Builder { set: self.set }
    }

    pub const fn builder() -> Builder {
        Builder { set: 0 }
    }
}

pub struct Builder {
    set: u128,
}

impl Builder {
    /// # Panics
    ///
    /// If the character is not ASCII.
    #[must_use]
    pub const fn c(mut self, c: char) -> Self {
        assert!(c.is_ascii(), "Can only match ASCII characters");
        self.set |= 1 << c as u32;
        self
    }

    /// # Panics
    ///
    /// If one of the characters is not ASCII.
    #[must_use]
    pub fn any_of<I: IntoIterator<Item = char>>(self, characters: I) -> Self {
        characters.into_iter().fold(self, Self::c)
    }

    /// # Panics
    ///
    /// If one of the characters is not ASCII.
    #[must_use]
    pub const fn range(mut self, from: char, to_inclusive: char) -> Self {
        let mut c = from as u32;
        while c <= to_inclusive as u32 {
            self = self.c(char::from_u32(c).expect("ASCII is below the surrogates"));
            c += 1;
        }
        self
    }

    pub const fn build(self) -> AsciiMatcher {
        AsciiMatcher { set: self.set }
    }
}
