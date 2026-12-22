use unicode_general_category::{GeneralCategory, get_general_category};

/// Functions for finding characters in strings or checking characters. Indexes are byte offsets.
pub struct Characters;

impl Characters {
    pub fn find(c: char, s: &str, start_index: usize) -> Option<usize> {
        s[start_index..].find(c).map(|index| start_index + index)
    }

    pub fn find_line_break(s: &str, start_index: usize) -> Option<usize> {
        s.as_bytes()[start_index..]
            .iter()
            .position(|b| matches!(b, b'\n' | b'\r'))
            .map(|index| start_index + index)
    }

    /// See <https://spec.commonmark.org/0.31.2/#blank-line>.
    pub fn is_blank(s: &str) -> bool {
        Self::skip_space_tab(s, 0, s.len()) == s.len()
    }

    pub fn has_non_space(s: &str) -> bool {
        let length = s.len();
        let skipped = Self::skip(' ', s, 0, length);
        skipped != length
    }

    pub fn is_letter(s: &str, index: usize) -> bool {
        s[index..].chars().next().is_some_and(|c| {
            c.is_ascii_alphabetic()
                || !c.is_ascii()
                    && matches!(
                        get_general_category(c),
                        GeneralCategory::UppercaseLetter
                            | GeneralCategory::LowercaseLetter
                            | GeneralCategory::TitlecaseLetter
                            | GeneralCategory::ModifierLetter
                            | GeneralCategory::OtherLetter
                    )
        })
    }

    pub fn is_space_or_tab(s: &str, index: usize) -> bool {
        matches!(s.as_bytes().get(index), Some(b' ' | b'\t'))
    }

    /// See <https://spec.commonmark.org/0.31.2/#unicode-punctuation-character>.
    pub fn is_punctuation_code_point(code_point: char) -> bool {
        if code_point.is_ascii() {
            return code_point.is_ascii_punctuation();
        }
        matches!(
            get_general_category(code_point),
            // General category "P" (punctuation)
            GeneralCategory::DashPunctuation
                | GeneralCategory::OpenPunctuation
                | GeneralCategory::ClosePunctuation
                | GeneralCategory::ConnectorPunctuation
                | GeneralCategory::OtherPunctuation
                | GeneralCategory::InitialPunctuation
                | GeneralCategory::FinalPunctuation
                // General category "S" (symbol)
                | GeneralCategory::MathSymbol
                | GeneralCategory::CurrencySymbol
                | GeneralCategory::ModifierSymbol
                | GeneralCategory::OtherSymbol
        )
    }

    /// Check whether the provided code point is a Unicode whitespace character as defined in the spec.
    ///
    /// See <https://spec.commonmark.org/0.31.2/#unicode-whitespace-character>.
    pub fn is_whitespace_code_point(code_point: char) -> bool {
        match code_point {
            ' ' | '\t' | '\n' | '\x0C' | '\r' => true,
            _ => {
                !code_point.is_ascii()
                    && get_general_category(code_point) == GeneralCategory::SpaceSeparator
            }
        }
    }

    pub fn skip(skip: char, s: &str, start_index: usize, end_index: usize) -> usize {
        end_index - s[start_index..end_index].trim_start_matches(skip).len()
    }

    /// The end of `s[last_index..end_index]` without the `skip` characters at its end.
    ///
    /// Java takes and returns the index of the last character instead, which is -1 for an empty string.
    pub fn skip_backwards(skip: char, s: &str, end_index: usize, last_index: usize) -> usize {
        last_index + s[last_index..end_index].trim_end_matches(skip).len()
    }

    pub fn skip_space_tab(s: &str, start_index: usize, end_index: usize) -> usize {
        end_index - s[start_index..end_index].trim_start_matches([' ', '\t']).len()
    }

    /// The end of `s[last_index..end_index]` without the spaces and tabs at its end, as [`Self::skip_backwards`].
    pub fn skip_space_tab_backwards(s: &str, end_index: usize, last_index: usize) -> usize {
        last_index + s[last_index..end_index].trim_end_matches([' ', '\t']).len()
    }
}

#[cfg(test)]
mod tests {
    use super::Characters;

    #[test]
    fn is_punctuation() {
        // From https://spec.commonmark.org/0.29/#ascii-punctuation-character
        let chars = [
            '!', '"', '#', '$', '%', '&', '\'', '(', ')', '*', '+', ',', '-', '.',
            '/', // (U+0021–2F)
            ':', ';', '<', '=', '>', '?', '@', // (U+003A–0040)
            '[', '\\', ']', '^', '_', '`', // (U+005B–0060)
            '{', '|', '}', '~', // (U+007B–007E)
        ];

        for c in chars {
            assert!(Characters::is_punctuation_code_point(c), "Expected to be punctuation: {c}");
        }
    }

    #[test]
    fn is_blank() {
        assert!(Characters::is_blank(""));
        assert!(Characters::is_blank(" "));
        assert!(Characters::is_blank("\t"));
        assert!(Characters::is_blank(" \t"));
        assert!(!Characters::is_blank("a"));
        assert!(!Characters::is_blank("\x0C"));
    }
}
