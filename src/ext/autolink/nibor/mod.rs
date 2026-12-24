// Directory adapted from https://github.com/robinst/autolink-java/tree/8b07a6911fd62871042c5b63412d3ac3489a0531/src/main/java/org/nibor/autolink
// Directory adapted from https://github.com/robinst/autolink-java/tree/8b07a6911fd62871042c5b63412d3ac3489a0531/src/test/java/org/nibor/autolink

//! What the extension uses of `org.nibor.autolink`: the URL and email links

#[cfg(test)]
mod autolink_test_case;
mod internal;
mod link_extractor;
mod link_type;
mod span;

pub use internal::link_span_impl::LinkSpanImpl;
pub use link_extractor::LinkExtractor;
pub use link_type::LinkType;
pub use span::Span;
