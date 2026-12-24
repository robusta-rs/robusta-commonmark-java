//! Extension for YAML front matter
//!
//! See [`YamlFrontMatterExtension`].

mod internal;
pub mod parser;
mod yaml_front_matter_block;
mod yaml_front_matter_extension;
mod yaml_front_matter_node;
mod yaml_front_matter_raw_content;
mod yaml_front_matter_visitor;

pub use yaml_front_matter_block::YamlFrontMatterBlock;
pub use yaml_front_matter_extension::YamlFrontMatterExtension;
pub use yaml_front_matter_node::YamlFrontMatterNode;
pub use yaml_front_matter_raw_content::YamlFrontMatterRawContent;
pub use yaml_front_matter_visitor::YamlFrontMatterVisitor;
