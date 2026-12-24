use std::{borrow::Cow, sync::LazyLock};

use regex::Regex;

use super::html5_entities::Html5Entities;

macro_rules! escapable {
    () => {
        r##"[!"#$%&'()*+,./:;<=>?@\[\\\]^_`{|}~-]"##
    };
}
macro_rules! entity {
    () => {
        "(?i-u:&(?:#x[a-f0-9]{1,6}|#[0-9]{1,7}|[a-z][a-z0-9]{1,31});)"
    };
}

static ENTITY_OR_ESCAPED_CHAR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(r"\\", escapable!(), "|", entity!())).expect("valid pattern")
});

pub struct Escaping;

impl Escaping {
    /// Replace entities and backslash escapes with literal characters.
    pub fn unescape_string(s: &str) -> Cow<'_, str> {
        if s.contains(['\\', '&']) {
            Self::replace_all(&ENTITY_OR_ESCAPED_CHAR, s, |input, sb| {
                if let Some(escaped) = input.strip_prefix('\\') {
                    sb.push_str(escaped);
                } else {
                    sb.push_str(&Html5Entities::entity_to_string(input));
                }
            })
        } else {
            Cow::Borrowed(s)
        }
    }

    pub fn normalize_label_content(input: &str) -> String {
        // Java's `trim` also removes control characters
        let trimmed = input.trim_matches(|c| c <= ' ');

        // This is necessary to correctly case fold "\u{1E9E}" (LATIN CAPITAL LETTER SHARP S) to "SS":
        // "\u{1E9E}".to_lowercase()  -> "\u{DF}" (LATIN SMALL LETTER SHARP S)
        // "\u{DF}".to_uppercase()  -> "SS"
        // Note that doing upper first (or only upper without lower) wouldn't work because:
        // "\u{1E9E}".to_uppercase()  -> "\u{1E9E}"
        let case_folded = trimmed.to_lowercase().to_uppercase();

        let mut sb = String::with_capacity(case_folded.len());
        for c in case_folded.chars() {
            if !matches!(c, ' ' | '\t' | '\r' | '\n') {
                sb.push(c);
            } else if !sb.ends_with(' ') {
                sb.push(' ');
            }
        }
        sb
    }

    fn replace_all<'s>(p: &Regex, s: &'s str, replacer: fn(&str, &mut String)) -> Cow<'s, str> {
        let mut matches = p.find_iter(s).peekable();
        if matches.peek().is_none() {
            return Cow::Borrowed(s);
        }

        let mut sb = String::with_capacity(s.len() + 16);
        let mut last_end = 0;
        for m in matches {
            sb.push_str(&s[last_end..m.start()]);
            replacer(m.as_str(), &mut sb);
            last_end = m.end();
        }
        sb.push_str(&s[last_end..]);
        Cow::Owned(sb)
    }
}
