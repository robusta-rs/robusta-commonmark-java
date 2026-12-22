#[derive(Default)]
pub struct BlockContent {
    sb: String,
    line_count: usize,
}

impl BlockContent {
    pub fn add(&mut self, line: &str) {
        if self.line_count != 0 {
            self.sb.push('\n');
        }
        self.sb.push_str(line);
        self.line_count += 1;
    }

    pub fn get_string(self) -> String {
        self.sb
    }
}
