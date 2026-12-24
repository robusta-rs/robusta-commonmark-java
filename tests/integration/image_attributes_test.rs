use robusta_commonmark_java::{
    Arena,
    ext::image::attributes::ImageAttributesExtension,
    node::SourceSpan,
    parser::{IncludeSourceSpans, Parser},
};

use crate::common::{html_renderer::HtmlRenderer, image_attributes_attribute_provider};

#[test]
fn base_case() {
    assert_rendering(
        "![text](/url.png){height=5}",
        "<p><img src=\"/url.png\" alt=\"text\" height=\"5\" /></p>\n",
    );

    assert_rendering(
        "![text](/url.png){height=5 width=6}",
        "<p><img src=\"/url.png\" alt=\"text\" height=\"5\" width=\"6\" /></p>\n",
    );

    assert_rendering(
        "![text](/url.png){height=99px   width=100px}",
        "<p><img src=\"/url.png\" alt=\"text\" height=\"99px\" width=\"100px\" /></p>\n",
    );

    assert_rendering(
        "![text](/url.png){width=100 height=100}",
        "<p><img src=\"/url.png\" alt=\"text\" width=\"100\" height=\"100\" /></p>\n",
    );

    assert_rendering(
        "![text](/url.png){height=4.8 width=3.14}",
        "<p><img src=\"/url.png\" alt=\"text\" height=\"4.8\" width=\"3.14\" /></p>\n",
    );

    assert_rendering(
        "![text](/url.png){Width=18 HeIgHt=1001}",
        "<p><img src=\"/url.png\" alt=\"text\" Width=\"18\" HeIgHt=\"1001\" /></p>\n",
    );

    assert_rendering(
        "![text](/url.png){height=green width=blue}",
        "<p><img src=\"/url.png\" alt=\"text\" height=\"green\" width=\"blue\" /></p>\n",
    );
}

#[test]
fn double_delimiters() {
    assert_rendering(
        "![text](/url.png){{height=5}}",
        "<p><img src=\"/url.png\" alt=\"text\" />{{height=5}}</p>\n",
    );
}

#[test]
fn mismatching_delimiters_are_ignored() {
    assert_rendering("![text](/url.png){", "<p><img src=\"/url.png\" alt=\"text\" />{</p>\n");
}

#[test]
fn unsupported_style_names_are_left_unchanged() {
    assert_rendering(
        "![text](/url.png){j=502 K=101 img=2 url=5}",
        "<p><img src=\"/url.png\" alt=\"text\" />{j=502 K=101 img=2 url=5}</p>\n",
    );
    assert_rendering(
        "![foo](/url.png){height=3 invalid}\n",
        "<p><img src=\"/url.png\" alt=\"foo\" />{height=3 invalid}</p>\n",
    );
    assert_rendering(
        "![foo](/url.png){height=3 *test*}\n",
        "<p><img src=\"/url.png\" alt=\"foo\" />{height=3 <em>test</em>}</p>\n",
    );
}

#[test]
fn style_with_no_value_is_ignored() {
    assert_rendering(
        "![text](/url.png){height}",
        "<p><img src=\"/url.png\" alt=\"text\" />{height}</p>\n",
    );
}

#[test]
fn repeated_style_name_uses_final_one() {
    assert_rendering(
        "![text](/url.png){height=4 height=5 width=1 height=6}",
        "<p><img src=\"/url.png\" alt=\"text\" height=\"6\" width=\"1\" /></p>\n",
    );
}

#[test]
fn style_values_are_escaped() {
    assert_rendering(
        "![text](/url.png){height=<img}",
        "<p><img src=\"/url.png\" alt=\"text\" height=\"&lt;img\" /></p>\n",
    );
    assert_rendering(
        "![text](/url.png){height=\"\"img}",
        "<p><img src=\"/url.png\" alt=\"text\" height=\"&quot;&quot;img\" /></p>\n",
    );
}

#[test]
fn image_alt_text_with_spaces() {
    assert_rendering(
        "![Android SDK Manager](/contrib/android-sdk-manager.png){height=502 width=101}",
        "<p><img src=\"/contrib/android-sdk-manager.png\" alt=\"Android SDK Manager\" height=\"502\" width=\"101\" /></p>\n",
    );
}

#[test]
fn image_alt_text_with_soft_line_break() {
    assert_rendering(
        "![foo\nbar](/url){height=101 width=202}\n",
        "<p><img src=\"/url\" alt=\"foo\nbar\" height=\"101\" width=\"202\" /></p>\n",
    );
}

#[test]
fn image_alt_text_with_hard_line_break() {
    assert_rendering(
        "![foo  \nbar](/url){height=506 width=1}\n",
        "<p><img src=\"/url\" alt=\"foo\nbar\" height=\"506\" width=\"1\" /></p>\n",
    );
}

#[test]
fn image_alt_text_with_entities() {
    assert_rendering(
        "![foo &auml;](/url){height=99 width=100}\n",
        "<p><img src=\"/url\" alt=\"foo \u{E4}\" height=\"99\" width=\"100\" /></p>\n",
    );
}

#[test]
fn text_nodes_are_unchanged() {
    assert_rendering("x{height=3 width=4}\n", "<p>x{height=3 width=4}</p>\n");
    assert_rendering("x {height=3 width=4}\n", "<p>x {height=3 width=4}</p>\n");
    assert_rendering("\\documentclass[12pt]{article}\n", "<p>\\documentclass[12pt]{article}</p>\n");
    assert_rendering(
        "some *text*{height=3 width=4}\n",
        "<p>some <em>text</em>{height=3 width=4}</p>\n",
    );
    assert_rendering("{NN} text", "<p>{NN} text</p>\n");
    assert_rendering("{}", "<p>{}</p>\n");
}

#[test]
fn source_spans() {
    let arena = Arena::new();
    let parser = Parser::builder()
        .extensions([&ImageAttributesExtension::create() as _])
        .include_source_spans(IncludeSourceSpans::BlocksAndInlines)
        .build();

    // This doesn't result in image attributes, so source spans should be for the single (merged) text node.
    let document = parser.parse(&arena, "x{height=3 width=4}\n");
    let block = document.get_first_child().unwrap();
    let text = block.get_first_child().unwrap();
    assert_eq!(*text.get_source_spans(), [SourceSpan::of(0, 0, 0, 19)]);
}

#[track_caller]
fn assert_rendering(source: &str, expected: &str) {
    let arena = Arena::new();
    let parser = Parser::builder().extensions([&ImageAttributesExtension::create() as _]).build();
    let renderer = HtmlRenderer {
        image_attribute_provider: Some(image_attributes_attribute_provider::set_attributes),
        ..HtmlRenderer::default()
    };
    let html = renderer.render(parser.parse(&arena, source));
    assert_eq!(html, expected, "{source:?}");
}
