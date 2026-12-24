use crate::ext::autolink::nibor::LinkType;

use super::{link_span_impl::LinkSpanImpl, scanner::Scanner};

/// Scan for email address starting from the trigger character "@".
///
/// Based on RFC 6531, but also scans invalid IDN. Doesn't match IP address in domain part or quoting in local part.
pub struct EmailScanner;

impl Scanner for EmailScanner {
    fn scan(&self, input: &str, trigger_index: usize, rewind_index: usize) -> Option<LinkSpanImpl> {
        let first = find_first(input, trigger_index, rewind_index)?;

        let after_at = trigger_index + 1;
        let last = find_last(input, after_at)?;

        Some(LinkSpanImpl::new(LinkType::Email, first, last + 1))
    }
}

// See "Local-part" in RFC 5321, plus extensions in RFC 6531
fn find_first(input: &str, trigger_index: usize, rewind_index: usize) -> Option<usize> {
    let mut first = None;
    let mut atom_boundary = true;
    for i in (rewind_index..trigger_index).rev() {
        let c = input.as_bytes()[i];
        if local_atom_allowed(c) {
            first = Some(i);
            atom_boundary = false;
        } else if c == b'.' {
            if atom_boundary {
                break;
            }
            atom_boundary = true;
        } else {
            break;
        }
    }
    first
}

// See "Domain" in RFC 5321, plus extension of "sub-domain" in RFC 6531
fn find_last(input: &str, begin_index: usize) -> Option<usize> {
    let mut first_in_sub_domain = true;
    let mut can_end_sub_domain = false;
    let mut first_dot = None;
    let mut last = None;
    for (i, &c) in input.as_bytes().iter().enumerate().skip(begin_index) {
        if first_in_sub_domain {
            if sub_domain_allowed(c) {
                last = Some(i);
                first_in_sub_domain = false;
                can_end_sub_domain = true;
            } else {
                break;
            }
        } else if c == b'.' {
            if !can_end_sub_domain {
                break;
            }
            first_in_sub_domain = true;
            if first_dot.is_none() {
                first_dot = Some(i);
            }
        } else if c == b'-' {
            can_end_sub_domain = false;
        } else if sub_domain_allowed(c) {
            last = Some(i);
            can_end_sub_domain = true;
        } else {
            break;
        }
    }
    // The domain must have a dot
    last.filter(|&last| first_dot.is_some_and(|first_dot| first_dot <= last))
}

// See "Atom" in RFC 5321, "atext" in RFC 5322
fn local_atom_allowed(c: u8) -> bool {
    c.is_ascii_alphanumeric() || !c.is_ascii() || b"!#$%&'*+-/=?^_`{|}~".contains(&c)
}

// See "sub-domain" in RFC 5321. Extension in RFC 6531 is simplified, this can also match invalid domains.
fn sub_domain_allowed(c: u8) -> bool {
    c.is_ascii_alphanumeric() || !c.is_ascii()
}

#[cfg(test)]
mod tests {
    use crate::ext::autolink::nibor::autolink_test_case;

    use super::*;

    #[test]
    fn not_linked() {
        assert_not_linked("");
        assert_not_linked("foo");
        assert_not_linked("@");
        assert_not_linked("a@");
        assert_not_linked("@a");
        assert_not_linked("@@@");
    }

    #[test]
    fn simple() {
        assert_linked("foo@example.com", "|foo@example.com|");
        assert_linked("foo.bar@example.com", "|foo.bar@example.com|");
    }

    #[test]
    fn allowed_text() {
        // I know, I know...
        assert_linked("#!$%&'*+-/=?^_`{}|~@example.org", "|#!$%&'*+-/=?^_`{}|~@example.org|");
    }

    #[test]
    fn space_separation() {
        assert_linked("foo a@b.com", "foo |a@b.com|");
        assert_linked("a@b.com foo", "|a@b.com| foo");
        assert_linked("\na@b.com", "\n|a@b.com|");
        assert_linked("a@b.com\n", "|a@b.com|\n");
    }

    #[test]
    fn special_separation() {
        assert_linked("(a@example.com)", "(|a@example.com|)");
        assert_linked("\"a@example.com\"", "\"|a@example.com|\"");
        assert_linked("\"a@example.com\"", "\"|a@example.com|\"");
        assert_linked(",a@example.com,", ",|a@example.com|,");
        assert_linked(":a@example.com:", ":|a@example.com|:");
        assert_linked(";a@example.com;", ";|a@example.com|;");
    }

    #[test]
    fn dots() {
        assert_not_linked(".@example.com");
        assert_not_linked("foo.@example.com");
        assert_linked(".foo@example.com", ".|foo@example.com|");
        assert_linked(".foo@example.com", ".|foo@example.com|");
        assert_linked("a..b@example.com", "a..|b@example.com|");
        assert_linked("a@example.com.", "|a@example.com|.");
    }

    #[test]
    fn domain_without_dot() {
        assert_not_linked("a@b");
        assert_not_linked("a@b.");
        assert_linked("a@b.com.", "|a@b.com|.");
    }

    #[test]
    fn dashes() {
        assert_linked("a@example.com-", "|a@example.com|-");
        assert_linked("a@foo-bar.com", "|a@foo-bar.com|");
        assert_not_linked("a@-foo.com");
        assert_not_linked("a@b-.");
    }

    #[test]
    fn dash_before_dot() {
        assert_not_linked("a@b-.com");
    }

    #[test]
    fn multiple() {
        assert_linked("a@example.com b@example.com", "|a@example.com| |b@example.com|");
        assert_linked("a@example.com @ b@example.com", "|a@example.com| @ |b@example.com|");
    }

    #[test]
    fn international() {
        assert_linked("üñîçøðé@example.com", "|üñîçøðé@example.com|");
        assert_linked("üñîçøðé@üñîçøðé.com", "|üñîçøðé@üñîçøðé.com|");
    }

    #[test]
    fn trigger_overlap() {
        // 'w' is a trigger character for WWW links. Make sure we can rewind enough.
        assert_linked("www@example.com", "|www@example.com|");
    }

    #[test]
    fn reply_level() {
        assert_linked(">foo@example.com", ">|foo@example.com|");
        assert_linked("> foo@example.com", "> |foo@example.com|");
        assert_linked(">>foo@example.com", ">>|foo@example.com|");
        assert_linked(">> foo@example.com", ">> |foo@example.com|");
        assert_linked("> > foo@example.com", "> > |foo@example.com|");
        assert_linked(">>>foo@example.com", ">>>|foo@example.com|");
        assert_linked(">>> foo@example.com", ">>> |foo@example.com|");
        assert_linked("> > > foo@example.com", "> > > |foo@example.com|");
    }

    #[track_caller]
    fn assert_linked(input: &str, expected: &str) {
        autolink_test_case::assert_linked(input, expected, LinkType::Email);
    }

    #[track_caller]
    fn assert_not_linked(input: &str) {
        autolink_test_case::assert_not_linked(input, LinkType::Email);
    }
}
