pub struct Parsing;

impl Parsing {
    pub const CODE_BLOCK_INDENT: usize = 4;

    pub fn columns_to_next_tab_stop(column: usize) -> usize {
        // Tab stop is 4
        4 - (column % 4)
    }
}
