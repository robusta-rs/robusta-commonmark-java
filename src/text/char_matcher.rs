/// Matcher interface for `char` values.
pub trait CharMatcher {
    fn matches(&self, c: char) -> bool;
}
