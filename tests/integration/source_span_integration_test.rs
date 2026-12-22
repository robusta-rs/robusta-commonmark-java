//! Spec and all extensions, with source spans enabled.

use robusta_commonmark_java::parser::IncludeSourceSpans;

use crate::{common::extensions, spec_integration_test::assert_html_rendering};

#[test]
fn html_rendering() {
    let parser =
        extensions::parser_builder().include_source_spans(IncludeSourceSpans::Blocks).build();
    assert_html_rendering(&parser);
}
