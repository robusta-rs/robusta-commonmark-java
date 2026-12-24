use crate::node::CustomBlock;

/// Alert block for highlighting important information using `[!TYPE]` syntax.
pub struct Alert {
    r#type: String,
}

impl CustomBlock for Alert {}

impl Alert {
    pub fn new(r#type: String) -> Self {
        Self { r#type }
    }

    pub fn get_type(&self) -> &str {
        &self.r#type
    }
}
