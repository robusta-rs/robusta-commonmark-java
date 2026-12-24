use robusta_commonmark_java::{
    Arena,
    ext::gfm::alerts::{Alert, AlertTitle, AlertsExtension},
    node::{Node, SourceSpan},
    parser::{IncludeSourceSpans, Parser},
};

use crate::common::{alert_html_node_renderer, html_renderer::HtmlRenderer, nodes::as_custom};

// Custom types

#[test]
fn custom_type() {
    assert_rendering(
        &AlertsExtension::builder().add_custom_type("INFO").build(),
        "> [!INFO]\n> Custom alert",
        "<div class=\"markdown-alert markdown-alert-info\" data-alert-type=\"info\">\n\
         <p class=\"markdown-alert-title\">Information</p>\n\
         <p>Custom alert</p>\n\
         </div>\n",
    );
}

#[test]
fn multiple_custom_types() {
    assert_rendering(
        &AlertsExtension::builder()
            .add_custom_type("INFO")
            .add_custom_type("SUCCESS")
            .add_custom_type("DANGER")
            .build(),
        "> [!INFO]\n> Info content\n\n> [!SUCCESS]\n> Success content\n\n> [!DANGER]\n> Danger content",
        "<div class=\"markdown-alert markdown-alert-info\" data-alert-type=\"info\">\n\
         <p class=\"markdown-alert-title\">Information</p>\n\
         <p>Info content</p>\n\
         </div>\n\
         <div class=\"markdown-alert markdown-alert-success\" data-alert-type=\"success\">\n\
         <p class=\"markdown-alert-title\">Success!</p>\n\
         <p>Success content</p>\n\
         </div>\n\
         <div class=\"markdown-alert markdown-alert-danger\" data-alert-type=\"danger\">\n\
         <p class=\"markdown-alert-title\">Danger!</p>\n\
         <p>Danger content</p>\n\
         </div>\n",
    );
}

#[test]
fn standard_types_with_custom_configured() {
    assert_rendering(
        &AlertsExtension::builder().add_custom_type("INFO").build(),
        "> [!NOTE]\n> Standard type",
        "<div class=\"markdown-alert markdown-alert-note\" data-alert-type=\"note\">\n\
         <p class=\"markdown-alert-title\">Note</p>\n\
         <p>Standard type</p>\n\
         </div>\n",
    );
}

// Custom type validation

#[test]
#[should_panic(expected = "Type must be uppercase: info")]
fn custom_type_must_be_uppercase() {
    AlertsExtension::builder().add_custom_type("info").build();
}

#[test]
#[should_panic(expected = "Type must not be empty")]
fn custom_type_must_not_be_empty() {
    AlertsExtension::builder().add_custom_type("").build();
}

// Overwriting types

#[test]
fn overwrite_standard_types() {
    let extension =
        AlertsExtension::builder().set_allowed_types(["IMPORTANT"]).add_custom_type("BUG").build();

    assert_rendering(
        &extension,
        "> [!NOTE]\n> Regular block quote",
        "<blockquote>\n<p>[!NOTE]\nRegular block quote</p>\n</blockquote>\n",
    );
    assert_rendering(
        &extension,
        "> [!TIP]\n> Regular block quote",
        "<blockquote>\n<p>[!TIP]\nRegular block quote</p>\n</blockquote>\n",
    );
    assert_rendering(
        &extension,
        "> [!IMPORTANT]\n> Alert",
        "<div class=\"markdown-alert markdown-alert-important\" data-alert-type=\"important\">\n\
         <p class=\"markdown-alert-title\">Important</p>\n\
         <p>Alert</p>\n\
         </div>\n",
    );
    assert_rendering(
        &extension,
        "> [!BUG]\n> Alert",
        "<div class=\"markdown-alert markdown-alert-bug\" data-alert-type=\"bug\">\n\
         <p class=\"markdown-alert-title\">Known Bug</p>\n\
         <p>Alert</p>\n\
         </div>\n",
    );
}

// Overwriting types validation

#[test]
#[should_panic(expected = "Type must be uppercase: info")]
fn overwrite_types_must_be_uppercase() {
    AlertsExtension::builder().set_allowed_types(["info"]).build();
}

#[test]
#[should_panic(expected = "Type must not be empty")]
fn overwrite_types_must_not_be_empty() {
    AlertsExtension::builder().set_allowed_types([""]).build();
}

// Custom titles

#[test]
fn custom_title() {
    assert_rendering(
        &custom_titles(),
        "> [!NOTE] Custom title\n> Note with a custom title",
        "<div class=\"markdown-alert markdown-alert-note\" data-alert-type=\"note\">\n\
         <p class=\"markdown-alert-title\">Custom title</p>\n\
         <p>Note with a custom title</p>\n\
         </div>\n",
    );
}

#[test]
fn custom_title_no_space() {
    assert_rendering(
        &custom_titles(),
        "> [!NOTE]Custom title\n> Note with a custom title",
        "<div class=\"markdown-alert markdown-alert-note\" data-alert-type=\"note\">\n\
         <p class=\"markdown-alert-title\">Custom title</p>\n\
         <p>Note with a custom title</p>\n\
         </div>\n",
    );
}

#[test]
fn custom_title_extra_space() {
    assert_rendering(
        &custom_titles(),
        "> [!NOTE]            Custom title  \n>    Note with a custom title",
        "<div class=\"markdown-alert markdown-alert-note\" data-alert-type=\"note\">\n\
         <p class=\"markdown-alert-title\">Custom title</p>\n\
         <p>Note with a custom title</p>\n\
         </div>\n",
    );
}

#[test]
fn custom_title_no_hard_line_break() {
    assert_rendering(
        &custom_titles(),
        "> [!NOTE] Custom title\\\n>    Note with a custom title",
        "<div class=\"markdown-alert markdown-alert-note\" data-alert-type=\"note\">\n\
         <p class=\"markdown-alert-title\">Custom title\\</p>\n\
         <p>Note with a custom title</p>\n\
         </div>\n",
    );
}

#[test]
fn custom_title_with_comment() {
    assert_rendering(
        &custom_titles(),
        "> [!NOTE] Custom title <!-- Comment -->  \n>    Note with a custom title",
        "<div class=\"markdown-alert markdown-alert-note\" data-alert-type=\"note\">\n\
         <p class=\"markdown-alert-title\">Custom title <!-- Comment --></p>\n\
         <p>Note with a custom title</p>\n\
         </div>\n",
    );
}

#[test]
fn custom_title_with_inline_formatting() {
    assert_rendering(
        &custom_titles(),
        "> [!NOTE] Custom _title <ins>with **formatting**</ins>_\n> Note with a custom title",
        "<div class=\"markdown-alert markdown-alert-note\" data-alert-type=\"note\">\n\
         <p class=\"markdown-alert-title\">Custom <em>title <ins>with <strong>formatting</strong></ins></em></p>\n\
         <p>Note with a custom title</p>\n\
         </div>\n",
    );
}

#[test]
fn custom_title_with_link_and_code() {
    assert_rendering(
        &custom_titles(),
        "> [!IMPORTANT] See [docs](https://example.com) or `run()`\n> Note with a custom title",
        "<div class=\"markdown-alert markdown-alert-important\" data-alert-type=\"important\">\n\
         <p class=\"markdown-alert-title\">See <a href=\"https://example.com\">docs</a> or <code>run()</code></p>\n\
         <p>Note with a custom title</p>\n\
         </div>\n",
    );
}

#[test]
fn custom_title_leading_empty_lines() {
    assert_rendering(
        &custom_titles(),
        ">\n>  \n> [!NOTE] Custom **title**\n> Note with a custom title",
        "<div class=\"markdown-alert markdown-alert-note\" data-alert-type=\"note\">\n\
         <p class=\"markdown-alert-title\">Custom <strong>title</strong></p>\n\
         <p>Note with a custom title</p>\n\
         </div>\n",
    );
}

#[test]
fn custom_title_no_overlapping_inlines() {
    assert_rendering(
        &custom_titles(),
        "> [!NOTE] Custom _title with **opening `delimiters\n> Note` with** closing delimiters_",
        "<div class=\"markdown-alert markdown-alert-note\" data-alert-type=\"note\">\n\
         <p class=\"markdown-alert-title\">Custom _title with **opening `delimiters</p>\n\
         <p>Note` with** closing delimiters_</p>\n\
         </div>\n",
    );
}

#[test]
fn custom_title_ignores_block_content() {
    assert_rendering(
        &custom_titles(),
        "> [!NOTE] ## Custom title looks like an ATX heading\n>But it's not",
        "<div class=\"markdown-alert markdown-alert-note\" data-alert-type=\"note\">\n\
         <p class=\"markdown-alert-title\">## Custom title looks like an ATX heading</p>\n\
         <p>But it's not</p>\n\
         </div>\n",
    );
}

#[test]
fn custom_title_no_body() {
    // Alerts with no body are allowed.
    assert_rendering(
        &custom_titles(),
        "> [!NOTE] Custom _title_\n>  \n>\n>",
        "<div class=\"markdown-alert markdown-alert-note\" data-alert-type=\"note\">\n\
         <p class=\"markdown-alert-title\">Custom <em>title</em></p>\n\
         </div>\n",
    );
}

#[test]
fn custom_title_no_body_no_space() {
    assert_rendering(
        &custom_titles(),
        "> [!NOTE] Custom _title_",
        "<div class=\"markdown-alert markdown-alert-note\" data-alert-type=\"note\">\n\
         <p class=\"markdown-alert-title\">Custom <em>title</em></p>\n\
         </div>\n",
    );
}

#[test]
fn only_trailing_whitespace_is_not_custom_title() {
    assert_rendering(
        &custom_titles(),
        "> [!NOTE]   \n> Body text",
        "<div class=\"markdown-alert markdown-alert-note\" data-alert-type=\"note\">\n\
         <p class=\"markdown-alert-title\">Note</p>\n\
         <p>Body text</p>\n\
         </div>\n",
    );
}

// Lazy continuation

#[test]
fn no_lazy_continuation_after_marker() {
    assert_rendering(
        &AlertsExtension::create(),
        "> [!NOTE]\nBody text",
        "<div class=\"markdown-alert markdown-alert-note\" data-alert-type=\"note\">\n\
         <p class=\"markdown-alert-title\">Note</p>\n\
         </div>\n\
         <p>Body text</p>\n",
    );
}

#[test]
fn no_lazy_continuation_after_title() {
    assert_rendering(
        &custom_titles(),
        "> [!NOTE] Custom title\nBody text",
        "<div class=\"markdown-alert markdown-alert-note\" data-alert-type=\"note\">\n\
         <p class=\"markdown-alert-title\">Custom title</p>\n\
         </div>\n\
         <p>Body text</p>\n",
    );
}

// Alert markers take precedence over link reference definitions

#[test]
fn alert_takes_precedence() {
    assert_rendering(
        &custom_titles(),
        "> [!NOTE]: https://example.com\n> Body text\n\n[!NOTE]",
        "<div class=\"markdown-alert markdown-alert-note\" data-alert-type=\"note\">\n\
         <p class=\"markdown-alert-title\">: https://example.com</p>\n\
         <p>Body text</p>\n\
         </div>\n\
         <p>[!NOTE]</p>\n",
    );
}

#[test]
fn alert_takes_precedence_before() {
    assert_rendering(
        &custom_titles(),
        "> [!NOTE]\n> Body text\n\n[!NOTE]: https://example.com",
        "<div class=\"markdown-alert markdown-alert-note\" data-alert-type=\"note\">\n\
         <p class=\"markdown-alert-title\">Note</p>\n\
         <p>Body text</p>\n\
         </div>\n",
    );
}

#[test]
fn alert_takes_precedence_after() {
    assert_rendering(
        &custom_titles(),
        "[!NOTE]: https://example.com\n\n> [!NOTE]\n> Body text",
        "<div class=\"markdown-alert markdown-alert-note\" data-alert-type=\"note\">\n\
         <p class=\"markdown-alert-title\">Note</p>\n\
         <p>Body text</p>\n\
         </div>\n",
    );
}

// Nested alerts

#[test]
fn no_nested_alerts_by_default() {
    assert_rendering(
        &AlertsExtension::create(),
        "> [!TIP]\n> Body\n\n- > [!TIP]\n   > Nested body",
        "<div class=\"markdown-alert markdown-alert-tip\" data-alert-type=\"tip\">\n\
         <p class=\"markdown-alert-title\">Tip</p>\n\
         <p>Body</p>\n\
         </div>\n\
         <ul>\n\
         <li>\n\
         <blockquote>\n\
         <p>[!TIP]\n\
         Nested body</p>\n\
         </blockquote>\n\
         </li>\n\
         </ul>\n",
    );
}

#[test]
fn no_nested_alerts_by_default_leading_empty_lines() {
    assert_rendering(
        &AlertsExtension::create(),
        ">\n>   \n> [!TIP]\n> Body\n\n- > [!TIP]\n   > Nested body",
        "<div class=\"markdown-alert markdown-alert-tip\" data-alert-type=\"tip\">\n\
         <p class=\"markdown-alert-title\">Tip</p>\n\
         <p>Body</p>\n\
         </div>\n\
         <ul>\n\
         <li>\n\
         <blockquote>\n\
         <p>[!TIP]\n\
         Nested body</p>\n\
         </blockquote>\n\
         </li>\n\
         </ul>\n",
    );
}

#[test]
fn nested_alerts() {
    let extension = AlertsExtension::builder().allow_nested_alerts(true).build();
    let source = [
        "> [!TIP]",
        "> Tip body",
        "> > [!IMPORTANT]",
        "> > Important body",
        "",
        "- > [!NOTE]",
        "  > Nested body",
        "  >",
        "  > 1. Ordered list body",
        "  >",
        "  >    > [!CAUTION]",
        "  >    >",
        "  >    > Deeply nested body",
    ]
    .join("\n");
    assert_rendering(
        &extension,
        &source,
        "<div class=\"markdown-alert markdown-alert-tip\" data-alert-type=\"tip\">\n\
         <p class=\"markdown-alert-title\">Tip</p>\n\
         <p>Tip body</p>\n\
         <div class=\"markdown-alert markdown-alert-important\" data-alert-type=\"important\">\n\
         <p class=\"markdown-alert-title\">Important</p>\n\
         <p>Important body</p>\n\
         </div>\n\
         </div>\n\
         <ul>\n\
         <li>\n\
         <div class=\"markdown-alert markdown-alert-note\" data-alert-type=\"note\">\n\
         <p class=\"markdown-alert-title\">Note</p>\n\
         <p>Nested body</p>\n\
         <ol>\n\
         <li>\n\
         <p>Ordered list body</p>\n\
         <div class=\"markdown-alert markdown-alert-caution\" data-alert-type=\"caution\">\n\
         <p class=\"markdown-alert-title\">Caution</p>\n\
         <p>Deeply nested body</p>\n\
         </div>\n\
         </li>\n\
         </ol>\n\
         </div>\n\
         </li>\n\
         </ul>\n",
    );
}

// AST

#[test]
fn alert_parsed_as_alert_node() {
    assert_alert(&AlertsExtension::create(), "> [!NOTE]\n> This is a note", "NOTE");
}

#[test]
fn custom_type_parsed_as_alert_node() {
    let extension = AlertsExtension::builder().add_custom_type("INFO").build();
    assert_alert(&extension, "> [!INFO]\n> Custom alert", "INFO");
}

#[test]
fn has_body() {
    for (source, expected) in [
        ("> [!NOTE]\n> Body text", true),
        ("> [!NOTE] Custom title\n> Body text", true),
        ("> [!NOTE]", false),
        ("> [!NOTE]\n>\n>", false),
        ("> [!NOTE] Custom title", false),
    ] {
        let arena = Arena::new();
        let node = parse(&arena, &custom_titles(), source).get_first_child().unwrap();
        assert_eq!(as_custom::<Alert>(node).unwrap().has_body(node), expected, "{source:?}");
    }
}

// Source positions

#[test]
fn title_source_position_preserved() {
    let arena = Arena::new();
    let document = parse(&arena, &custom_titles(), "> [!NOTE] Custom title\n> Body text");
    let title = get_title(document.get_first_child());

    // "Custom title" is at column 10, length 12 in line 0
    assert_eq!(*title.get_source_spans(), [SourceSpan::of(0, 10, 10, 12)]);
}

#[test]
fn title_source_position_preserved_between_blocks() {
    let arena = Arena::new();
    let source = "- List\n\n> [!NOTE] Custom title\n> Body text\n\nPlain paragraph";
    let document = parse(&arena, &custom_titles(), source);
    let title = get_title(document.get_first_child().unwrap().get_next());

    // "Custom title" is at column 10, length 12 in line 2
    assert_eq!(*title.get_source_spans(), [SourceSpan::of(2, 10, 18, 12)]);
}

#[test]
fn title_source_position_with_leading_and_trailing_spaces() {
    let arena = Arena::new();
    let source = "> [!NOTE]    Custom title   \n> Body text";
    let document = parse(&arena, &custom_titles(), source);
    let title = get_title(document.get_first_child());

    // Both leading and trailing spaces are trimmed
    assert_eq!(*title.get_source_spans(), [SourceSpan::of(0, 13, 13, 12)]);
}

#[test]
fn title_with_inline_formatting_source_position() {
    let arena = Arena::new();
    let document = parse(&arena, &custom_titles(), "> [!NOTE] Custom _title_\n> Body text");
    let title = get_title(document.get_first_child());

    // "Custom _title_" is at column 10, length 14
    assert_eq!(*title.get_source_spans(), [SourceSpan::of(0, 10, 10, 14)]);

    // First child: "Custom " text node
    let first_text = title.get_first_child().unwrap();
    assert_text(first_text, "Custom ", SourceSpan::of(0, 10, 10, 7));

    // Second child: emphasis node containing "title"
    let emphasis = first_text.get_next().unwrap();
    assert!(emphasis.as_emphasis().is_some());
    assert_eq!(*emphasis.get_source_spans(), [SourceSpan::of(0, 17, 17, 7)]);

    // Text inside emphasis: "title"
    assert_text(emphasis.get_first_child().unwrap(), "title", SourceSpan::of(0, 18, 18, 5));
}

#[test]
fn title_with_nested_inline_formatting_source_position() {
    let arena = Arena::new();
    let source = "> [!NOTE] Text with **bold _and italic_**\n> Body text";
    let document = parse(&arena, &custom_titles(), source);
    let title = get_title(document.get_first_child());

    // "Text with **bold _and italic_**" is at column 10, length 31
    assert_eq!(*title.get_source_spans(), [SourceSpan::of(0, 10, 10, 31)]);

    // First child: "Text with " text node
    let first_text = title.get_first_child().unwrap();
    assert_text(first_text, "Text with ", SourceSpan::of(0, 10, 10, 10));

    // Second child: strong emphasis node
    let strong = first_text.get_next().unwrap();
    assert!(strong.as_strong_emphasis().is_some());
    assert_eq!(*strong.get_source_spans(), [SourceSpan::of(0, 20, 20, 21)]);

    // Inside strong: "bold " text
    let bold_text = strong.get_first_child().unwrap();
    assert_text(bold_text, "bold ", SourceSpan::of(0, 22, 22, 5));

    // Inside strong: emphasis node with "and italic"
    let emphasis = bold_text.get_next().unwrap();
    assert!(emphasis.as_emphasis().is_some());
    assert_eq!(*emphasis.get_source_spans(), [SourceSpan::of(0, 27, 27, 12)]);

    // Text inside emphasis: "and italic"
    assert_text(emphasis.get_first_child().unwrap(), "and italic", SourceSpan::of(0, 28, 28, 10));
}

fn custom_titles() -> AlertsExtension {
    AlertsExtension::builder().allow_custom_titles(true).build()
}

fn parse<'a>(arena: &'a Arena<'a>, extension: &AlertsExtension, source: &'a str) -> &'a Node<'a> {
    Parser::builder()
        .extensions([extension as _])
        .include_source_spans(IncludeSourceSpans::BlocksAndInlines)
        .build()
        .parse(arena, source)
}

/// The custom title of an alert.
#[track_caller]
fn get_title<'a>(alert: Option<&'a Node<'a>>) -> &'a Node<'a> {
    let alert = alert.filter(|node| as_custom::<Alert>(node).is_some()).unwrap();
    alert.get_first_child().filter(|node| as_custom::<AlertTitle>(node).is_some()).unwrap()
}

#[track_caller]
fn assert_text(node: &Node, expected: &str, expected_source_span: SourceSpan) {
    assert_eq!(node.as_text().unwrap().get_literal(), expected);
    assert_eq!(*node.get_source_spans(), [expected_source_span]);
}

#[track_caller]
fn assert_rendering(extension: &AlertsExtension, source: &str, expected: &str) {
    let arena = Arena::new();
    let renderer = HtmlRenderer {
        custom_node_renderer: Some(alert_html_node_renderer::render),
        ..HtmlRenderer::default()
    };
    let html = renderer.render(parse(&arena, extension, source));
    assert_eq!(html, expected, "{source:?}");
}

#[track_caller]
fn assert_alert(extension: &AlertsExtension, source: &str, expected_type: &str) {
    let arena = Arena::new();
    let document = parse(&arena, extension, source);
    let alert = as_custom::<Alert>(document.get_first_child().unwrap()).unwrap();
    assert_eq!(alert.get_type(), expected_type);
}
