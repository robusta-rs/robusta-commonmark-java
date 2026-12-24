use robusta_commonmark_java::{node::SourceSpan, parser::SourceLine};

#[test]
fn test_substring() {
    let line = SourceLine::of("abcd", Some(SourceSpan::of(3, 10, 13, 4)));

    assert_source_line(line.substring(0, 4), "abcd", Some(SourceSpan::of(3, 10, 13, 4)));
    assert_source_line(line.substring(0, 3), "abc", Some(SourceSpan::of(3, 10, 13, 3)));
    assert_source_line(line.substring(0, 2), "ab", Some(SourceSpan::of(3, 10, 13, 2)));
    assert_source_line(line.substring(0, 1), "a", Some(SourceSpan::of(3, 10, 13, 1)));
    assert_source_line(line.substring(0, 0), "", None);

    assert_source_line(line.substring(1, 4), "bcd", Some(SourceSpan::of(3, 11, 14, 3)));
    assert_source_line(line.substring(1, 3), "bc", Some(SourceSpan::of(3, 11, 14, 2)));

    assert_source_line(line.substring(3, 4), "d", Some(SourceSpan::of(3, 13, 16, 1)));
    assert_source_line(line.substring(4, 4), "", None);
}

#[test]
#[should_panic(expected = "byte")]
fn test_substring_begin_out_of_bounds() {
    SourceLine::of("abcd", Some(SourceSpan::of(3, 10, 13, 4))).substring(3, 2);
}

#[test]
#[should_panic(expected = "byte")]
fn test_substring_end_out_of_bounds() {
    SourceLine::of("abcd", Some(SourceSpan::of(3, 10, 13, 4))).substring(0, 5);
}

#[track_caller]
fn assert_source_line(
    source_line: SourceLine,
    expected_content: &str,
    expected_source_span: Option<SourceSpan>,
) {
    assert_eq!(source_line.get_content(), expected_content);
    assert_eq!(source_line.get_source_span(), expected_source_span);
}
