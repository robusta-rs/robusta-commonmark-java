use crate::ext::autolink::nibor::LinkType;

use super::{link_span_impl::LinkSpanImpl, scanner::Scanner, scanners::find_url_end};

/// Scan for URLs starting from the trigger character ":", requires "://".
///
/// Based on RFC 3986.
pub struct UrlScanner;

impl Scanner for UrlScanner {
    fn scan(&self, input: &str, trigger_index: usize, rewind_index: usize) -> Option<LinkSpanImpl> {
        let after_slash_slash = trigger_index + 3;
        if after_slash_slash >= input.len() || !input[trigger_index + 1..].starts_with("//") {
            return None;
        }

        let first = find_first(input, trigger_index, rewind_index)?;
        let last = find_url_end(input, after_slash_slash)?;

        Some(LinkSpanImpl::new(LinkType::Url, first, last + 1))
    }
}

// See "scheme" in RFC 3986
fn find_first(input: &str, trigger_index: usize, rewind_index: usize) -> Option<usize> {
    let mut first = None;
    let mut digit = None;
    for i in (rewind_index..trigger_index).rev() {
        let c = input.as_bytes()[i];
        if c.is_ascii_alphabetic() {
            first = Some(i);
        } else if c.is_ascii_digit() {
            digit = Some(i);
        } else if !scheme_special(c) {
            break;
        }
    }
    // We don't want to extract "abc://foo" out of "1abc://foo".
    // ".abc://foo" and others are ok though, as they feel more like separators.
    first.filter(|&first| digit.is_none_or(|digit| first != digit + 1))
}

fn scheme_special(c: u8) -> bool {
    matches!(c, b'+' | b'-' | b'.')
}

#[cfg(test)]
mod tests {
    use crate::ext::autolink::nibor::autolink_test_case;

    use super::*;

    #[test]
    fn not_linked() {
        assert_not_linked("");
        assert_not_linked("foo");
        assert_not_linked(":");
        assert_not_linked("://");
        assert_not_linked(":::");
    }

    #[test]
    fn schemes() {
        assert_not_linked("://foo");
        assert_not_linked("1://foo");
        assert_not_linked("123://foo");
        assert_not_linked("+://foo");
        assert_not_linked("-://foo");
        assert_not_linked(".://foo");
        assert_not_linked("1abc://foo");
        assert_linked("a://foo", "|a://foo|");
        assert_linked("a123://foo", "|a123://foo|");
        assert_linked("a123b://foo", "|a123b://foo|");
        assert_linked("a+b://foo", "|a+b://foo|");
        assert_linked("a-b://foo", "|a-b://foo|");
        assert_linked("a.b://foo", "|a.b://foo|");
        assert_linked("ABC://foo", "|ABC://foo|");
    }

    #[test]
    fn authority() {
        assert_linked("ab://", "ab://");
        assert_linked("http://", "http://");
        assert_linked("http:// ", "http:// ");
        assert_linked("\"http://\"", "\"http://\"");
        assert_linked("\"http://...\", ", "\"http://...\", ");
        assert_linked("http://a.", "|http://a|.");
    }

    #[test]
    fn linking() {
        assert_linked("ab://c", "|ab://c|");
        assert_linked("http://example.org/", "|http://example.org/|");
        assert_linked("http://example.org/123", "|http://example.org/123|");
        assert_linked(
            "http://example.org/?foo=test&bar=123",
            "|http://example.org/?foo=test&bar=123|",
        );
        assert_linked("http://example.org/?foo=%20", "|http://example.org/?foo=%20|");
        assert_linked("http://example.org/%3C", "|http://example.org/%3C|");
    }

    #[test]
    fn scheme_separated_by_non_alphanumeric() {
        assert_linked(".http://example.org/", ".|http://example.org/|");
    }

    #[test]
    fn space_characters_stop_url() {
        assert_linked("foo http://example.org/", "foo |http://example.org/|");
        assert_linked("http://example.org/ bar", "|http://example.org/| bar");
        assert_linked("http://example.org/\tbar", "|http://example.org/|\tbar");
        assert_linked("http://example.org/\nbar", "|http://example.org/|\nbar");
        assert_linked("http://example.org/\u{B}bar", "|http://example.org/|\u{B}bar");
        assert_linked("http://example.org/\u{C}bar", "|http://example.org/|\u{C}bar");
        assert_linked("http://example.org/\rbar", "|http://example.org/|\rbar");
    }

    #[test]
    fn illegal_characters_stop_url() {
        assert_linked("http://example.org/<", "|http://example.org/|<");
        assert_linked("http://example.org/>", "|http://example.org/|>");
        assert_linked("http://example.org/<>", "|http://example.org/|<>");
        assert_linked("http://example.org/\0", "|http://example.org/|\0");
        assert_linked("http://example.org/\u{E}", "|http://example.org/|\u{E}");
        assert_linked("http://example.org/\u{7F}", "|http://example.org/|\u{7F}");
        assert_linked("http://example.org/\u{9F}", "|http://example.org/|\u{9F}");
    }

    #[test]
    fn delimiter_at_end() {
        assert_linked("http://example.org/.", "|http://example.org/|.");
        assert_linked("http://example.org/..", "|http://example.org/|..");
        assert_linked("http://example.org/,", "|http://example.org/|,");
        assert_linked("http://example.org/:", "|http://example.org/|:");
        assert_linked("http://example.org/?", "|http://example.org/|?");
        assert_linked("http://example.org/!", "|http://example.org/|!");
        assert_linked("http://example.org/;", "|http://example.org/|;");
    }

    #[test]
    fn matching_punctuation() {
        assert_linked("http://example.org/a(b)", "|http://example.org/a(b)|");
        assert_linked("http://example.org/a[b]", "|http://example.org/a[b]|");
        assert_linked("http://example.org/a{b}", "|http://example.org/a{b}|");
        assert_linked("http://example.org/a'b'", "|http://example.org/a'b'|");
        assert_linked("(http://example.org/)", "(|http://example.org/|)");
        assert_linked("[http://example.org/]", "[|http://example.org/|]");
        assert_linked("{http://example.org/}", "{|http://example.org/|}");
        assert_linked("\"http://example.org/\"", "\"|http://example.org/|\"");
        assert_linked("'http://example.org/'", "'|http://example.org/|'");
        assert_linked("http://foo[.]example[.]org/abc/", "|http://foo[.]example[.]org/abc/|");
    }

    #[test]
    fn matching_punctuation_tricky() {
        assert_linked("((http://example.org/))", "((|http://example.org/|))");
        assert_linked("((http://example.org/a(b)))", "((|http://example.org/a(b)|))");
        assert_linked("[(http://example.org/)]", "[(|http://example.org/|)]");
        assert_linked("(http://example.org/).", "(|http://example.org/|).");
        assert_linked("(http://example.org/.)", "(|http://example.org/|.)");
        assert_linked("http://example.org/>", "|http://example.org/|>");
        // not sure about these
        assert_linked("http://example.org/(", "|http://example.org/|(");
        assert_linked("http://example.org/(.", "|http://example.org/|(.");
        assert_linked("http://example.org/]()", "|http://example.org/|]()");
    }

    #[test]
    fn quotes() {
        assert_linked("http://example.org/'_(foo)", "|http://example.org/'_(foo)|");
        assert_linked("http://example.org/'_(foo)'", "|http://example.org/'_(foo)'|");
        assert_linked("http://example.org/''", "|http://example.org/''|");
        assert_linked("http://example.org/'''", "|http://example.org/''|'");
        assert_linked("http://example.org/'.", "|http://example.org/|'.");
        assert_linked("http://example.org/it's", "|http://example.org/it's|");
        // " not allowed in URLs
        assert_linked("http://example.org/\"a", "|http://example.org/|\"a");
        assert_linked("http://example.org/\"a\"", "|http://example.org/|\"a\"");
        // ` not allowed in URLs
        assert_linked("http://example.org/`a", "|http://example.org/|`a");
        assert_linked("http://example.org/`a`", "|http://example.org/|`a`");
    }

    #[test]
    fn html() {
        assert_linked("http://example.org\">", "|http://example.org|\">");
        assert_linked("http://example.org'>", "|http://example.org|'>");
        assert_linked("http://example.org\"/>", "|http://example.org|\"/>");
        assert_linked("http://example.org'/>", "|http://example.org|'/>");
        assert_linked("http://example.org<p>", "|http://example.org|<p>");
        assert_linked("http://example.org</p>", "|http://example.org|</p>");
    }

    #[test]
    fn css() {
        assert_linked("http://example.org\");", "|http://example.org|\");");
        assert_linked("http://example.org');", "|http://example.org|');");
    }

    #[test]
    fn slash() {
        assert_linked("http://example.org/", "|http://example.org/|");
        assert_linked("http://example.org/a/", "|http://example.org/a/|");
        assert_linked("http://example.org//", "|http://example.org//|");
    }

    #[test]
    fn multiple() {
        assert_linked("http://one.org/ http://two.org/", "|http://one.org/| |http://two.org/|");
        assert_linked("http://one.org/ : http://two.org/", "|http://one.org/| : |http://two.org/|");
        assert_linked(
            "(http://one.org/)(http://two.org/)",
            "(|http://one.org/|)(|http://two.org/|)",
        );
    }

    #[test]
    fn international() {
        assert_linked("http://üñîçøðé.com/ä", "|http://üñîçøðé.com/ä|");
        assert_linked("http://example.org/\u{A1}", "|http://example.org/\u{A1}|");
        assert_linked("http://example.org/\u{A2}", "|http://example.org/\u{A2}|");
    }

    #[test]
    fn unicode_whitespace() {
        let whitespace = [
            '\u{A0}',   // no-break space
            '\u{2000}', // en quad
            '\u{2001}', // em quad
            '\u{2002}', // en space
            '\u{2003}', // em space
            '\u{2004}', // three-per-em space
            '\u{2005}', // four-per-em space
            '\u{2006}', // six-per-em space
            '\u{2007}', // figure space
            '\u{2008}', // punctuation space
            '\u{2009}', // thin space
            '\u{200A}', // hair space
            '\u{2028}', // line separator
            '\u{2029}', // paragraph separator
            '\u{202F}', // narrow no-break space
            '\u{205F}', // medium mathematical space
            '\u{3000}', // ideographic space
        ];

        for c in whitespace {
            assert_linked(&format!("http://example.org{c}"), &format!("|http://example.org|{c}"));
        }
    }

    #[test]
    fn reply_level() {
        assert_linked(">http://example.org/", ">|http://example.org/|");
        assert_linked("> http://example.org/", "> |http://example.org/|");
        assert_linked(">>http://example.org/", ">>|http://example.org/|");
        assert_linked(">> http://example.org/", ">> |http://example.org/|");
        assert_linked("> > http://example.org/", "> > |http://example.org/|");
        assert_linked(">>>http://example.org/", ">>>|http://example.org/|");
        assert_linked(">>> http://example.org/", ">>> |http://example.org/|");
        assert_linked("> > > http://example.org/", "> > > |http://example.org/|");
    }

    #[track_caller]
    fn assert_linked(input: &str, expected: &str) {
        autolink_test_case::assert_linked(input, expected, LinkType::Url);
    }

    #[track_caller]
    fn assert_not_linked(input: &str) {
        autolink_test_case::assert_not_linked(input, LinkType::Url);
    }
}
