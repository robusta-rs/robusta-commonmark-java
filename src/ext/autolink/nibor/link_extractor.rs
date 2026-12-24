use super::{
    LinkSpanImpl, LinkType, Span,
    internal::{
        email_scanner::EmailScanner, scanner::Scanner, span_impl::SpanImpl,
        url_scanner::UrlScanner, www_scanner::WwwScanner,
    },
};

/// Extracts links from input.
///
/// Create and configure an extractor using [`Self::builder`], then call [`Self::extract_spans`].
pub struct LinkExtractor {
    url_scanner: Option<UrlScanner>,
    www_scanner: Option<WwwScanner>,
    email_scanner: Option<EmailScanner>,
}

impl LinkExtractor {
    fn new(
        url_scanner: Option<UrlScanner>,
        www_scanner: Option<WwwScanner>,
        email_scanner: Option<EmailScanner>,
    ) -> Self {
        Self { url_scanner, www_scanner, email_scanner }
    }

    pub fn builder() -> Builder {
        Builder { link_types: vec![LinkType::Url, LinkType::Email, LinkType::Www] }
    }

    /// Extract the links from the input text.
    ///
    /// Returns a lazy iterator for the links in order that they appear in the input.
    fn extract_links<'t>(&'t self, input: &'t str) -> LinkIterator<'t> {
        LinkIterator { link_extractor: self, input, index: 0, rewind_index: 0 }
    }

    /// Extract spans from the input text. A span is a substring of the input and represents either a link
    /// or plain text outside a link.
    ///
    /// Returns a lazy iterator for the spans in order that they appear in the input.
    pub fn extract_spans<'t>(&'t self, input: &'t str) -> SpanIterator<'t> {
        SpanIterator { input, link_iterator: self.extract_links(input), index: 0, next_link: None }
    }

    fn trigger(&self, c: u8) -> Option<&dyn Scanner> {
        match c {
            b':' => self.url_scanner.as_ref().map(|scanner| scanner as _),
            b'@' => self.email_scanner.as_ref().map(|scanner| scanner as _),
            b'w' => self.www_scanner.as_ref().map(|scanner| scanner as _),
            _ => None,
        }
    }
}

/// Builder for configuring link extractor.
pub struct Builder {
    link_types: Vec<LinkType>,
}

impl Builder {
    /// The link types that should be extracted (by default, all types are extracted)
    pub fn link_types(mut self, link_types: &[LinkType]) -> Self {
        self.link_types = link_types.to_vec();
        self
    }

    /// Returns the configured link extractor.
    pub fn build(self) -> LinkExtractor {
        let url_scanner = self.link_types.contains(&LinkType::Url).then_some(UrlScanner);
        let www_scanner = self.link_types.contains(&LinkType::Www).then_some(WwwScanner);
        let email_scanner = self.link_types.contains(&LinkType::Email).then_some(EmailScanner);
        LinkExtractor::new(url_scanner, www_scanner, email_scanner)
    }
}

struct LinkIterator<'t> {
    link_extractor: &'t LinkExtractor,
    input: &'t str,
    index: usize,
    rewind_index: usize,
}

impl Iterator for LinkIterator<'_> {
    type Item = LinkSpanImpl;

    fn next(&mut self) -> Option<LinkSpanImpl> {
        while self.index < self.input.len() {
            if let Some(scanner) = self.link_extractor.trigger(self.input.as_bytes()[self.index])
                && let Some(link) = scanner.scan(self.input, self.index, self.rewind_index)
            {
                self.index = link.get_end_index();
                self.rewind_index = self.index;
                return Some(link);
            }
            self.index += 1;
        }
        None
    }
}

pub struct SpanIterator<'t> {
    input: &'t str,
    link_iterator: LinkIterator<'t>,
    index: usize,
    next_link: Option<LinkSpanImpl>,
}

impl SpanIterator<'_> {
    fn next_text_span(&mut self, end_index: usize) -> Span {
        let span = SpanImpl::new(self.index, end_index);
        self.index = end_index;
        Span::Text(span)
    }
}

impl Iterator for SpanIterator<'_> {
    type Item = Span;

    fn next(&mut self) -> Option<Span> {
        if self.index >= self.input.len() {
            return None;
        }

        let Some(next_link) = self.next_link.take().or_else(|| self.link_iterator.next()) else {
            return Some(self.next_text_span(self.input.len()));
        };

        if self.index < next_link.get_begin_index() {
            // text before link, return plain
            let span = self.next_text_span(next_link.get_begin_index());
            self.next_link = Some(next_link);
            Some(span)
        } else {
            // at link, return it and make sure we continue after it next time
            self.index = next_link.get_end_index();
            Some(Span::Link(next_link))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn span_and_link_sequences() {
        assert_eq!(extract_spans_as_text("test"), ["test"]);
        assert_eq!(extract_spans_as_text("http://example.org"), ["http://example.org"]);
        assert_eq!(
            extract_spans_as_text("test http://example.org"),
            ["test ", "http://example.org"]
        );
        assert_eq!(
            extract_spans_as_text("http://example.org test"),
            ["http://example.org", " test"]
        );
        assert_eq!(
            extract_spans_as_text("http://example.org https://example.com"),
            ["http://example.org", " ", "https://example.com"]
        );
    }

    #[test]
    fn link_starts_after_the_previous_one() {
        assert_eq!(extract_spans_as_text("a@b.com/c@d.com"), ["a@b.com", "/c@d.com"]);
        assert_eq!(extract_spans_as_text("a@b.com://x"), ["a@b.com", "://x"]);
    }

    fn extract_spans_as_text(input: &str) -> Vec<&str> {
        LinkExtractor::builder()
            .build()
            .extract_spans(input)
            .map(|span| &input[span.get_begin_index()..span.get_end_index()])
            .collect()
    }
}
