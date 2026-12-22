pub fn find_url_end(input: &str, begin_index: usize) -> Option<usize> {
    let mut round = 0;
    let mut square = 0;
    let mut curly = 0;
    let mut single_quote = false;
    let mut last = None;
    for (i, c) in input[begin_index..].char_indices() {
        // The index of the last byte of `c`
        let i = begin_index + i + c.len_utf8() - 1;
        match c {
            // These are part of "fragment percent-encode set" which means they need to be
            // percent-encoded in an URL: https://url.spec.whatwg.org/#fragment-percent-encode-set
            '\0'..='\x1F' | ' ' | '"' | '<' | '>' | '`' | '\x7F'..='\u{9F}'
            // The above can never be part of an URL, so stop now. See RFC 3986 and RFC 3987.
            // Some characters are not in the above list, even they are not in "unreserved" or "reserved":
            //   '\\', '^', '{', '|', '}'
            // The reason for this is that other link detectors also allow them. Also see below, we require
            // the braces to be balanced.
            | '\u{A0}' // no-break space
            | '\u{2000}'..='\u{200A}' // en quad to hair space
            | '\u{2028}' // line separator
            | '\u{2029}' // paragraph separator
            | '\u{202F}' // narrow no-break space
            | '\u{205F}' // medium mathematical space
            | '\u{3000}' // ideographic space
            => {
                // While these are allowed by RFC 3987, they are Unicode whitespace characters
                // that look like a space, so it would be confusing not to end URLs.
                // They are also excluded from IDNs by some browsers.
                break;
            }
            '?' | '!' | '.' | ',' | ':' | ';' => {
                // These may be part of an URL but not at the end
            }
            '/' => {
                // This may be part of an URL and at the end, but not if the previous character can't be the end of an URL
                if last == Some(i - 1) {
                    last = Some(i);
                }
            }
            '(' => round += 1,
            ')' => {
                round -= 1;
                if round >= 0 {
                    last = Some(i);
                } else {
                    // More closing than opening brackets, stop now
                    break;
                }
            }
            '[' => {
                // Allowed in IPv6 address host
                square += 1;
            }
            ']' => {
                // Allowed in IPv6 address host
                square -= 1;
                if square >= 0 {
                    last = Some(i);
                } else {
                    // More closing than opening brackets, stop now
                    break;
                }
            }
            '{' => curly += 1,
            '}' => {
                curly -= 1;
                if curly >= 0 {
                    last = Some(i);
                } else {
                    // More closing than opening brackets, stop now
                    break;
                }
            }
            '\'' => {
                single_quote = !single_quote;
                if !single_quote {
                    last = Some(i);
                }
            }
            _ => last = Some(i),
        }
    }
    last
}
