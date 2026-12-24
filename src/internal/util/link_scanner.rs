use crate::parser::beta::Scanner;

pub struct LinkScanner;

impl LinkScanner {
    /// Attempt to scan the contents of a link label (inside the brackets), stopping after the content or returning
    /// false. The stopped position can bei either the closing `]`, or the end of the line if the label continues on the
    /// next line.
    pub fn scan_link_label_content(scanner: &mut Scanner<'_>) -> bool {
        while scanner.has_next() {
            match scanner.peek() {
                '\\' => {
                    scanner.next();
                    if Self::is_escapable(scanner.peek()) {
                        scanner.next();
                    }
                }
                ']' => return true,
                // spec: Unescaped square bracket characters are not allowed inside the opening and closing
                // square brackets of link labels.
                '[' => return false,
                _ => scanner.next(),
            }
        }
        true
    }

    /// Whether the label has more than 999 characters, which Java counts as UTF-16 code units.
    pub fn is_label_too_long(label: &str) -> bool {
        label.len() > 999 && label.encode_utf16().count() > 999
    }

    /// Attempt to scan a link destination, stopping after the destination or returning false.
    pub fn scan_link_destination(scanner: &mut Scanner<'_>) -> bool {
        if !scanner.has_next() {
            return false;
        }

        if scanner.next_char('<') {
            while scanner.has_next() {
                match scanner.peek() {
                    '\\' => {
                        scanner.next();
                        if Self::is_escapable(scanner.peek()) {
                            scanner.next();
                        }
                    }
                    '\n' | '<' => return false,
                    '>' => {
                        scanner.next();
                        return true;
                    }
                    _ => scanner.next(),
                }
            }
            false
        } else {
            Self::scan_link_destination_with_balanced_parens(scanner)
        }
    }

    pub fn scan_link_title(scanner: &mut Scanner<'_>) -> bool {
        if !scanner.has_next() {
            return false;
        }

        let end_delimiter = match scanner.peek() {
            '"' => '"',
            '\'' => '\'',
            '(' => ')',
            _ => return false,
        };
        scanner.next();

        if !Self::scan_link_title_content(scanner, end_delimiter) {
            return false;
        }
        if !scanner.has_next() {
            return false;
        }
        scanner.next();
        true
    }

    pub fn scan_link_title_content(scanner: &mut Scanner<'_>, end_delimiter: char) -> bool {
        while scanner.has_next() {
            let c = scanner.peek();
            if c == '\\' {
                scanner.next();
                if Self::is_escapable(scanner.peek()) {
                    scanner.next();
                }
            } else if c == end_delimiter {
                return true;
            } else if end_delimiter == ')' && c == '(' {
                // unescaped '(' in title within parens is invalid
                return false;
            } else {
                scanner.next();
            }
        }
        true
    }

    // spec: a nonempty sequence of characters that does not start with <, does not include ASCII space or control
    // characters, and includes parentheses only if (a) they are backslash-escaped or (b) they are part of a balanced
    // pair of unescaped parentheses
    fn scan_link_destination_with_balanced_parens(scanner: &mut Scanner<'_>) -> bool {
        let mut parens = 0;
        let mut empty = true;
        while scanner.has_next() {
            let c = scanner.peek();
            match c {
                ' ' => return !empty && parens == 0,
                '\\' => {
                    scanner.next();
                    if Self::is_escapable(scanner.peek()) {
                        scanner.next();
                    }
                }
                '(' => {
                    parens += 1;
                    // Limit to 32 nested parens for pathological cases
                    if parens > 32 {
                        return false;
                    }
                    scanner.next();
                }
                ')' => {
                    if parens == 0 {
                        return true;
                    }
                    parens -= 1;
                    scanner.next();
                }
                _ => {
                    // or control character
                    if c.is_control() {
                        return !empty && parens == 0;
                    }
                    scanner.next();
                }
            }
            empty = false;
        }
        parens == 0
    }

    pub fn is_escapable(c: char) -> bool {
        c.is_ascii_punctuation()
    }
}
