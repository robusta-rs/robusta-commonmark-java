use super::{LinkExtractor, LinkType, Span};

#[track_caller]
pub fn assert_linked(input: &str, expected: &str, expected_link_type: LinkType) {
    for link_extractor in link_extractors(expected_link_type) {
        let result = render_extracted_spans(&link_extractor, input, Some(expected_link_type));
        assert_eq!(result, expected, "{input:?}");
    }
}

#[track_caller]
pub fn assert_not_linked(input: &str, link_type: LinkType) {
    for link_extractor in link_extractors(link_type) {
        assert_eq!(render_extracted_spans(&link_extractor, input, None), input);
    }
}

/// Extracts only `link_type`, and all types.
fn link_extractors(link_type: LinkType) -> [LinkExtractor; 2] {
    [LinkExtractor::builder().link_types(&[link_type]).build(), LinkExtractor::builder().build()]
}

#[track_caller]
fn render_extracted_spans(
    link_extractor: &LinkExtractor,
    input: &str,
    expected_link_type: Option<LinkType>,
) -> String {
    let mut sb = String::new();
    for span in link_extractor.extract_spans(input) {
        let text = &input[span.get_begin_index()..span.get_end_index()];
        if let Span::Link(link) = span {
            assert_eq!(Some(link.get_type()), expected_link_type, "{input:?}");
            sb.push_str(&format!("|{text}|"));
        } else {
            sb.push_str(text);
        }
    }
    sb
}
