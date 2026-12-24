use robusta_commonmark_java::node::SourceSpan;

#[test]
fn test_sub_span() {
    let span = SourceSpan::of(1, 2, 3, 5);

    assert_eq!(span.sub_span(0), span);
    assert_eq!(span.sub_span_to(0, 5), span);

    assert_eq!(span.sub_span(1), SourceSpan::of(1, 3, 4, 4));
    assert_eq!(span.sub_span(2), SourceSpan::of(1, 4, 5, 3));
    assert_eq!(span.sub_span(3), SourceSpan::of(1, 5, 6, 2));
    assert_eq!(span.sub_span(4), SourceSpan::of(1, 6, 7, 1));
    // Not sure if empty spans are useful, but it probably makes sense to mirror how substrings work
    assert_eq!(span.sub_span(5), SourceSpan::of(1, 7, 8, 0));
    assert_eq!(&"abcde"[5..], "");

    assert_eq!(span.sub_span_to(0, 5), SourceSpan::of(1, 2, 3, 5));
    assert_eq!(span.sub_span_to(0, 4), SourceSpan::of(1, 2, 3, 4));
    assert_eq!(span.sub_span_to(0, 3), SourceSpan::of(1, 2, 3, 3));
    assert_eq!(span.sub_span_to(0, 2), SourceSpan::of(1, 2, 3, 2));
    assert_eq!(span.sub_span_to(0, 1), SourceSpan::of(1, 2, 3, 1));
    assert_eq!(span.sub_span_to(0, 0), SourceSpan::of(1, 2, 3, 0));
    assert_eq!(&"abcde"[0..1], "a");
    assert_eq!(&"abcde"[0..0], "");

    assert_eq!(span.sub_span_to(1, 4), SourceSpan::of(1, 3, 4, 3));
    assert_eq!(span.sub_span_to(2, 3), SourceSpan::of(1, 4, 5, 1));
}

#[test]
#[should_panic(expected = "begin_index 6 must be <= length 5")]
fn test_sub_span_begin_index_out_of_bounds() {
    let _ = SourceSpan::of(1, 2, 3, 5).sub_span(6);
}

#[test]
#[should_panic(expected = "end_index 6 must be <= length 5")]
fn test_sub_span_end_index_out_of_bounds() {
    let _ = SourceSpan::of(1, 2, 3, 5).sub_span_to(0, 6);
}

#[test]
#[should_panic(expected = "begin_index 2 must be <= end_index 1")]
fn test_sub_span_begin_index_greater_than_end_index() {
    let _ = SourceSpan::of(1, 2, 3, 5).sub_span_to(2, 1);
}
