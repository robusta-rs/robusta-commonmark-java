//! Parsing input text to AST nodes (see [`Parser`])

pub mod beta;
pub mod block;
pub mod delimiter;
mod include_source_spans;
mod inline_parser;
mod inline_parser_context;
mod inline_parser_factory;
#[expect(clippy::module_inception)]
mod parser;
mod post_processor;
mod source_line;
mod source_lines;

pub use crate::internal::document_parser::BlockType;
pub use include_source_spans::IncludeSourceSpans;
pub use inline_parser::InlineParser;
pub use inline_parser_context::InlineParserContext;
pub use inline_parser_factory::InlineParserFactory;
pub use parser::{Builder, Parser, ParserExtension};
pub use post_processor::PostProcessor;
pub use source_line::SourceLine;
pub use source_lines::SourceLines;
