#[derive(Clone, Copy)]
pub struct BlockContinueImpl {
    new_index: Option<usize>,
    new_column: Option<usize>,
    finalize: bool,
}

impl BlockContinueImpl {
    pub fn new(new_index: Option<usize>, new_column: Option<usize>, finalize: bool) -> Self {
        Self { new_index, new_column, finalize }
    }

    pub fn get_new_index(self) -> Option<usize> {
        self.new_index
    }

    pub fn get_new_column(self) -> Option<usize> {
        self.new_column
    }

    pub fn is_finalize(self) -> bool {
        self.finalize
    }
}
