use crate::ext::autolink::nibor::LinkType;

pub struct LinkSpanImpl {
    link_type: LinkType,
    begin_index: usize,
    end_index: usize,
}

impl LinkSpanImpl {
    pub fn new(link_type: LinkType, begin_index: usize, end_index: usize) -> Self {
        Self { link_type, begin_index, end_index }
    }

    pub fn get_type(&self) -> LinkType {
        self.link_type
    }

    pub fn get_begin_index(&self) -> usize {
        self.begin_index
    }

    pub fn get_end_index(&self) -> usize {
        self.end_index
    }
}
