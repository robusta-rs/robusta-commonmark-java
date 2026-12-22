pub struct SpanImpl {
    begin_index: usize,
    end_index: usize,
}

impl SpanImpl {
    pub fn new(begin_index: usize, end_index: usize) -> Self {
        Self { begin_index, end_index }
    }

    pub fn get_begin_index(&self) -> usize {
        self.begin_index
    }

    pub fn get_end_index(&self) -> usize {
        self.end_index
    }
}
