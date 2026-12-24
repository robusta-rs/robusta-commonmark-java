use robusta_commonmark_java::{Arena, parser::Parser};

use crate::common::assert_rendering;

#[test]
fn backtick_info() {
    let arena = Arena::new();
    let document = Parser::builder().build().parse(&arena, "```info ~ test\ncode\n```");
    let code_block = document.get_first_child().unwrap().as_fenced_code_block().unwrap();
    assert_eq!(code_block.get_info(), "info ~ test");
    assert_eq!(code_block.get_literal(), "code\n");
}

#[test]
fn backtick_info_can_start_with_tilde() {
    let arena = Arena::new();
    let document = Parser::builder().build().parse(&arena, "```~/.bashrc\ncode\n```\n");
    let code_block = document.get_first_child().unwrap().as_fenced_code_block().unwrap();
    assert_eq!(code_block.get_fence_character(), Some("`"));
    assert_eq!(code_block.get_opening_fence_length(), Some(3));
    assert_eq!(code_block.get_info(), "~/.bashrc");
    assert_eq!(code_block.get_literal(), "code\n");
}

#[test]
fn tilde_info_can_start_with_backtick() {
    assert_rendering(
        "~~~`info`\ncode\n~~~\n",
        "<pre><code class=\"language-`info`\">code\n</code></pre>\n",
    );
}

#[test]
fn backtick_info_doesnt_allow_backtick() {
    assert_rendering(
        "```info ` test\ncode\n```",
        "<p>```info ` test\ncode</p>\n<pre><code></code></pre>\n",
    );
}

#[test]
fn backtick_and_tilde_cant_be_mixed() {
    assert_rendering("``~`\ncode\n``~`", "<p><code>~` code </code>~`</p>\n");
}

#[test]
fn closing_can_have_spaces_after() {
    assert_rendering("```\ncode\n```   ", "<pre><code>code\n</code></pre>\n");
}

#[test]
fn closing_can_not_have_non_spaces() {
    assert_rendering("```\ncode\n``` a", "<pre><code>code\n``` a\n</code></pre>\n");
}

#[test]
fn issue151() {
    assert_rendering(
        "```\nthis code\n\nshould not have BRs or paragraphs in it\nok\n```",
        "<pre><code>this code\n\nshould not have BRs or paragraphs in it\nok\n</code></pre>\n",
    );
}
