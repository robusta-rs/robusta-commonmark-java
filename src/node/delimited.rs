/// A node that uses delimiters in the source form (e.g. `*bold*`).
pub trait Delimited<'a> {
    /// The opening (beginning) delimiter, e.g. `*`
    fn get_opening_delimiter(&self) -> Option<&'a str>;

    /// The closing (ending) delimiter, e.g. `*`
    fn get_closing_delimiter(&self) -> Option<&'a str>;
}
