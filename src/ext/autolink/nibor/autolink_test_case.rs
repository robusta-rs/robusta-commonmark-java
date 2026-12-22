use super::{LinkExtractor, LinkType, Span};

#[track_caller]
pub fn assert_linked(input: &str, expected: &str, expected_link_type: LinkType) {
    assert_eq!(render_extracted_spans(input, Some(expected_link_type)), expected, "{input:?}");
}

#[track_caller]
pub fn assert_not_linked(input: &str) {
    assert_eq!(render_extracted_spans(input, None), input);
}

#[track_caller]
fn render_extracted_spans(input: &str, expected_link_type: Option<LinkType>) -> String {
    let mut sb = String::new();
    for span in LinkExtractor.extract_spans(input) {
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
