use crate::ext::autolink::nibor::LinkType;

use super::{link_span_impl::LinkSpanImpl, scanner::Scanner, scanners::find_url_end};

/// Scan for WWW addresses such as "www.example.org" starting from the trigger character "w".
/// Requires "www." at the beginning and an additional dot in the domain.
///
/// Based on RFC 3986.
pub struct WwwScanner;

impl Scanner for WwwScanner {
    fn scan(&self, input: &str, trigger_index: usize, rewind_index: usize) -> Option<LinkSpanImpl> {
        let after_dot = trigger_index + 4;
        if after_dot >= input.len() || !is_www(input, trigger_index) {
            return None;
        }

        let first = find_first(input, trigger_index, rewind_index)?;
        let last = find_last(input, after_dot)?;

        Some(LinkSpanImpl::new(LinkType::Www, first, last + 1))
    }
}

fn find_first(input: &str, begin_index: usize, rewind_index: usize) -> Option<usize> {
    if begin_index == rewind_index {
        return Some(begin_index);
    }

    // Is the character before www. allowed?
    is_allowed(input.as_bytes()[begin_index - 1]).then_some(begin_index)
}

fn find_last(input: &str, begin_index: usize) -> Option<usize> {
    let last = find_url_end(input, begin_index)?;

    // Make sure there is at least one dot after the first dot,
    // so www.something is not allowed, but www.something.co.uk is
    (begin_index + 1..last).any(|pointer| input.as_bytes()[pointer] == b'.').then_some(last)
}

fn is_allowed(c: u8) -> bool {
    c != b'.' && !c.is_ascii_alphanumeric()
}

fn is_www(input: &str, trigger_index: usize) -> bool {
    input[trigger_index + 1..].starts_with("ww.")
}

#[cfg(test)]
mod tests {
    use crate::ext::autolink::nibor::autolink_test_case;

    use super::*;

    #[test]
    fn not_linked() {
        assert_not_linked("");
        assert_not_linked("wwwsomething.com");
        assert_not_linked("ww.foo.com");
        assert_not_linked("w.bar.foo.co");
        assert_not_linked("www.something");
        assert_not_linked("www.go");
        assert_not_linked("foo.www.fo.uk");
        assert_not_linked("www..com");
        assert_not_linked("wwww.toomany.com");
    }

    #[test]
    fn linked() {
        assert_linked("www.s.com", "|www.s.com|");
        assert_linked("www.fo.uk", "|www.fo.uk|");
        assert_linked("foo:www.fo.uk", "foo:|www.fo.uk|");
        assert_linked("foo-www.fo.uk", "foo-|www.fo.uk|");
    }

    #[test]
    fn html() {
        assert_linked(
            "<a href=\"somelink\">www.example.org</a>",
            "<a href=\"somelink\">|www.example.org|</a>",
        );
        assert_linked(
            "<a href=\"www.example.org\">sometext</a>",
            "<a href=\"|www.example.org|\">sometext</a>",
        );
        assert_linked("<p>www.example.org</p>", "<p>|www.example.org|</p>");
    }

    #[test]
    fn multiple() {
        assert_linked("www.one.org/ www.two.org/", "|www.one.org/| |www.two.org/|");
        assert_linked("www.one.org/ : www.two.org/", "|www.one.org/| : |www.two.org/|");
        assert_linked("(www.one.org/)(www.two.org/)", "(|www.one.org/|)(|www.two.org/|)");
    }

    #[test]
    fn international() {
        assert_linked("www.üñîçøðé.com/ä", "|www.üñîçøðé.com/ä|");
        assert_linked("www.example.org/\u{A1}", "|www.example.org/\u{A1}|");
        assert_linked("www.example.org/\u{A2}", "|www.example.org/\u{A2}|");
    }

    #[test]
    fn reply_level() {
        assert_linked(">www.example.org/", ">|www.example.org/|");
        assert_linked("> www.example.org/", "> |www.example.org/|");
        assert_linked(">>www.example.org/", ">>|www.example.org/|");
        assert_linked(">> www.example.org/", ">> |www.example.org/|");
        assert_linked("> > www.example.org/", "> > |www.example.org/|");
        assert_linked(">>>www.example.org/", ">>>|www.example.org/|");
        assert_linked(">>> www.example.org/", ">>> |www.example.org/|");
        assert_linked("> > > www.example.org/", "> > > |www.example.org/|");
    }

    #[track_caller]
    fn assert_linked(input: &str, expected: &str) {
        autolink_test_case::assert_linked(input, expected, LinkType::Www);
    }

    #[track_caller]
    fn assert_not_linked(input: &str) {
        autolink_test_case::assert_not_linked(input, LinkType::Www);
    }
}
