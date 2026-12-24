/// The types of strings that can be automatically turned into links.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutolinkType {
    /// URL such as `http://example.com`
    Url,
    /// Email address such as `foo@example.com`
    Email,
    /// URL such as `www.example.com`
    Www,
}
