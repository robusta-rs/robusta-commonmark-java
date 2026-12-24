use robusta_commonmark_java::{
    Arena,
    ext::gfm::alerts::{Alert, AlertsExtension},
    parser::Parser,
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

#[track_caller]
fn assert_rendering(extension: &AlertsExtension, source: &str, expected: &str) {
    let arena = Arena::new();
    let parser = Parser::builder().extensions([extension as _]).build();
    let renderer = HtmlRenderer {
        custom_node_renderer: Some(alert_html_node_renderer::render),
        ..HtmlRenderer::default()
    };
    let html = renderer.render(parser.parse(&arena, source));
    assert_eq!(html, expected, "{source:?}");
}

#[track_caller]
fn assert_alert(extension: &AlertsExtension, source: &str, expected_type: &str) {
    let arena = Arena::new();
    let document = Parser::builder().extensions([extension as _]).build().parse(&arena, source);
    let alert = as_custom::<Alert>(document.get_first_child().unwrap()).unwrap();
    assert_eq!(alert.get_type(), expected_type);
}
