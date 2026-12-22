/// Type of extracted link.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkType {
    /// URL such as `http://example.com`
    Url,
    /// Email address such as `foo@example.com`
    Email,
}
