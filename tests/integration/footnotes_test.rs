use robusta_commonmark_java::{
    Arena,
    ext::footnotes::{FootnoteDefinition, FootnoteReference, FootnotesExtension, InlineFootnote},
    node::{Node, SourceSpan},
    parser::{IncludeSourceSpans, Parser},
};

use crate::common::nodes::{as_custom, get_children};

#[test]
fn def_block_start() {
    for s in ["1", "a", "^", "*", "\\a", "🙂", "&0"] {
        let input = format!("[^{s}]: footnote\n");
        let arena = Arena::new();
        let doc = parse(&arena, &input);
        assert_eq!(find_definition(doc).get_label(), s);
    }

    for s in ["", " ", "a b", "]", "\r", "\n", "\t"] {
        let input = format!("[^{s}]: footnote\n");
        let arena = Arena::new();
        let doc = parse(&arena, &input);
        assert!(try_find::<FootnoteDefinition>(doc).is_none(), "input: {input:?}");
    }
}

#[test]
fn def_block_start_interrupts() {
    // This is different from a link reference definition, which can only be at the start of paragraphs.
    let arena = Arena::new();
    let doc = parse(&arena, "test\n[^1]: footnote\n");
    let paragraph = doc.get_first_child().unwrap();
    assert!(paragraph.as_paragraph().is_some());
    assert_text("test", paragraph.get_last_child());
    assert_eq!(find_definition(doc).get_label(), "1");
}

#[test]
fn def_block_start_indented() {
    let arena = Arena::new();
    let doc1 = parse(&arena, "   [^1]: footnote\n");
    assert_eq!(find_definition(doc1).get_label(), "1");
    let doc2 = parse(&arena, "    [^1]: footnote\n");
    assert!(try_find::<FootnoteDefinition>(doc2).is_none());
}

#[test]
fn def_multiple() {
    let arena = Arena::new();
    let doc = parse(&arena, "[^1]: foo\n[^2]: bar\n");
    let defs = find_all::<FootnoteDefinition>(doc);
    let labels: Vec<_> = defs
        .into_iter()
        .map(|def| as_custom::<FootnoteDefinition>(def).unwrap().get_label())
        .collect();
    assert_eq!(labels, ["1", "2"]);
}

#[test]
fn def_block_start_after_link_reference_definition() {
    let arena = Arena::new();
    let doc = parse(&arena, "[foo]: /url\n[^1]: footnote\n");
    let link_reference_def = doc.get_first_child().unwrap().as_link_reference_definition().unwrap();
    assert_eq!(link_reference_def.get_label(), "foo");
    assert_eq!(find_definition(doc).get_label(), "1");
}

#[test]
fn def_contains_paragraph() {
    let arena = Arena::new();
    let doc = parse(&arena, "[^1]: footnote\n");
    let paragraph = find::<FootnoteDefinition>(doc).get_first_child().unwrap();
    assert!(paragraph.as_paragraph().is_some());
    assert_text("footnote", paragraph.get_first_child());
}

#[test]
fn def_block_start_spaces_after_colon() {
    let arena = Arena::new();
    let doc = parse(&arena, "[^1]:        footnote\n");
    let paragraph = find::<FootnoteDefinition>(doc).get_first_child().unwrap();
    assert!(paragraph.as_paragraph().is_some());
    assert_text("footnote", paragraph.get_first_child());
}

#[test]
fn def_contains_indented_code_block() {
    let arena = Arena::new();
    let doc = parse(&arena, "[^1]:\n        code\n");
    let code_block = find::<FootnoteDefinition>(doc).get_first_child().unwrap();
    assert_eq!(code_block.as_indented_code_block().unwrap().get_literal(), "code\n");
}

#[test]
fn def_contains_multiple_lines() {
    let arena = Arena::new();
    let doc = parse(&arena, "[^1]: footnote\nstill\n");
    assert_eq!(find_definition(doc).get_label(), "1");
    let paragraph = find::<FootnoteDefinition>(doc).get_first_child().unwrap();
    assert!(paragraph.as_paragraph().is_some());
    assert_text("footnote", paragraph.get_first_child());
    assert_text("still", paragraph.get_last_child());
}

#[test]
fn def_contains_multiple_paragraphs() {
    let arena = Arena::new();
    let doc = parse(&arena, "[^1]: footnote p1\n\n    footnote p2\n");
    assert_eq!(find_definition(doc).get_label(), "1");
    let p1 = find::<FootnoteDefinition>(doc).get_first_child().unwrap();
    assert!(p1.as_paragraph().is_some());
    assert_text("footnote p1", p1.get_first_child());
    let p2 = p1.get_next().unwrap();
    assert!(p2.as_paragraph().is_some());
    assert_text("footnote p2", p2.get_first_child());
}

#[test]
fn def_followed_by_paragraph() {
    let arena = Arena::new();
    let doc = parse(&arena, "[^1]: footnote\n\nnormal paragraph\n");
    assert_eq!(find_definition(doc).get_label(), "1");
    let def = find::<FootnoteDefinition>(doc);
    assert_text("footnote", def.get_first_child().unwrap().get_first_child());
    assert_text("normal paragraph", def.get_next().unwrap().get_first_child());
}

#[test]
fn def_contains_list() {
    let arena = Arena::new();
    let doc = parse(&arena, "[^1]: - foo\n    - bar\n");
    assert_eq!(find_definition(doc).get_label(), "1");
    let list = find::<FootnoteDefinition>(doc).get_first_child().unwrap();
    assert!(list.as_bullet_list().is_some());
    let item1 = list.get_first_child().unwrap();
    let item2 = list.get_last_child().unwrap();
    assert_text("foo", item1.get_first_child().unwrap().get_first_child());
    assert_text("bar", item2.get_first_child().unwrap().get_first_child());
}

#[test]
fn def_interrupted_by_others() {
    let arena = Arena::new();
    let doc = parse(&arena, "[^1]: footnote\n# Heading\n");
    assert_eq!(find_definition(doc).get_label(), "1");
    let heading = doc.get_last_child().unwrap();
    assert!(heading.as_heading().is_some());
    assert_text("Heading", heading.get_first_child());
}

#[test]
fn reference() {
    let arena = Arena::new();
    let doc = parse(&arena, "Test [^foo]\n\n[^foo]: /url\n");
    assert_eq!(find_reference(doc).get_label(), "foo");
}

#[test]
fn reference_no_definition() {
    let arena = Arena::new();
    let doc = parse(&arena, "Test [^foo]\n");
    assert!(try_find::<FootnoteReference>(doc).is_none());
}

#[test]
fn ref_with_emphasis_inside() {
    // No emphasis inside footnote reference, should just be treated as text
    let arena = Arena::new();
    let doc = parse(&arena, "Test [^*foo*]\n\n[^*foo*]: def\n");
    assert_eq!(find_reference(doc).get_label(), "*foo*");
    let r#ref = find::<FootnoteReference>(doc);
    assert!(r#ref.get_first_child().is_none());
    let paragraph = doc.get_first_child().unwrap();
    let text = paragraph.get_first_child().unwrap();
    assert_text("Test ", Some(text));
    assert!(text.get_next() == Some(r#ref));
    assert!(paragraph.get_last_child() == Some(r#ref));
}

#[test]
fn ref_with_emphasis_around() {
    // Emphasis around footnote reference, the * inside needs to be removed from emphasis processing
    let arena = Arena::new();
    let doc = parse(&arena, "Test *abc [^foo*] def*\n\n[^foo*]: def\n");
    assert_eq!(find_reference(doc).get_label(), "foo*");
    let r#ref = find::<FootnoteReference>(doc);
    assert_text("abc ", r#ref.get_previous());
    assert_text(" def", r#ref.get_next());
    assert!(r#ref.get_parent().unwrap().as_emphasis().is_some());
}

#[test]
fn ref_after_bang() {
    let arena = Arena::new();
    let doc = parse(&arena, "Test![^foo]\n\n[^foo]: def\n");
    assert_eq!(find_reference(doc).get_label(), "foo");
    let paragraph = doc.get_first_child().unwrap();
    assert_text("Test!", paragraph.get_first_child());
}

#[test]
fn ref_as_label_only() {
    // [^bar] is a footnote but [foo] is just text, because full reference links (text `foo`, label `^bar`) don't
    // resolve as footnotes. If `[foo][^bar]` fails to parse as a bracket, `[^bar]` by itself needs to be tried.
    let arena = Arena::new();
    let doc = parse(&arena, "Test [foo][^bar]\n\n[^bar]: footnote\n");
    assert_eq!(find_reference(doc).get_label(), "bar");
    let paragraph = doc.get_first_child().unwrap();
    assert_text("Test [foo]", paragraph.get_first_child());
}

#[test]
fn ref_with_empty_label() {
    // [^bar] is a footnote but [] is just text, because collapsed reference links don't resolve as footnotes
    let arena = Arena::new();
    let doc = parse(&arena, "Test [^bar][]\n\n[^bar]: footnote\n");
    assert_eq!(find_reference(doc).get_label(), "bar");
    let paragraph = doc.get_first_child().unwrap();
    assert_text("Test ", paragraph.get_first_child());
    assert_text("[]", paragraph.get_last_child());
}

#[test]
fn ref_with_bracket() {
    // Not a footnote, [ needs to be escaped
    let arena = Arena::new();
    let doc = parse(&arena, "Test [^f[oo]\n\n[^f[oo]: /url\n");
    assert!(try_find::<FootnoteReference>(doc).is_none());
}

#[test]
fn ref_with_backslash() {
    let arena = Arena::new();
    let doc = parse(&arena, "[^\\foo]\n\n[^\\foo]: note\n");
    assert_eq!(find_reference(doc).get_label(), "\\foo");
    assert_eq!(find_definition(doc).get_label(), "\\foo");
}

#[test]
fn prefer_inline_link() {
    let arena = Arena::new();
    let doc = parse(&arena, "Test [^bar](/url)\n\n[^bar]: footnote\n");
    assert!(try_find::<FootnoteReference>(doc).is_none());
}

#[test]
fn prefer_reference_link() {
    // This is tricky because `[^*foo*][foo]` is a valid link already. If `[foo]` was not defined, the first bracket
    // would be a footnote.
    let arena = Arena::new();
    let doc = parse(&arena, "Test [^*foo*][foo]\n\n[^*foo*]: /url\n\n[foo]: /url");
    assert!(try_find::<FootnoteReference>(doc).is_none());
}

#[test]
fn reference_link_without_definition() {
    // Similar to previous test but there's no definition
    let arena = Arena::new();
    let doc = parse(&arena, "Test [^*foo*][foo]\n\n[^*foo*]: def\n");
    assert_eq!(find_reference(doc).get_label(), "*foo*");
    let paragraph = doc.get_first_child().unwrap();
    assert_text("Test ", paragraph.get_first_child());
    assert_text("[foo]", paragraph.get_last_child());
}

#[test]
fn footnote_in_link() {
    // Expected to behave the same way as a link within a link, see https://spec.commonmark.org/0.31.2/#example-518
    // i.e. the first (inner) link is parsed, which means the outer one becomes plain text, as nesting links is not
    // allowed.
    let arena = Arena::new();
    let doc =
        parse(&arena, "[link with footnote ref [^1]](https://example.com)\n\n[^1]: footnote\n");
    assert_eq!(find_reference(doc).get_label(), "1");
    let paragraph = doc.get_first_child().unwrap();
    assert_text("[link with footnote ref ", paragraph.get_first_child());
    assert_text("](https://example.com)", paragraph.get_last_child());
}

#[test]
fn footnote_with_marker_in_link() {
    let arena = Arena::new();
    let doc =
        parse(&arena, "[link with footnote ref ![^1]](https://example.com)\n\n[^1]: footnote\n");
    assert_eq!(find_reference(doc).get_label(), "1");
    let paragraph = doc.get_first_child().unwrap();
    assert_text("[link with footnote ref !", paragraph.get_first_child());
    assert_text("](https://example.com)", paragraph.get_last_child());
}

#[test]
fn inline_footnote() {
    let arena = Arena::new();
    let extension = FootnotesExtension::builder().inline_footnotes(true).build();
    let parser = Parser::builder().extensions([&extension as _]).build();

    {
        let doc = parser.parse(&arena, "Test ^[inline footnote]");
        assert_text("Test ", doc.get_first_child().unwrap().get_first_child());
        let r#fn = find::<InlineFootnote>(doc);
        assert_text("inline footnote", r#fn.get_first_child());
    }

    {
        let doc = parser.parse(&arena, "Test \\^[not inline footnote]");
        assert!(try_find::<InlineFootnote>(doc).is_none());
    }

    {
        let doc = parser.parse(&arena, "Test ^[not inline footnote");
        assert!(try_find::<InlineFootnote>(doc).is_none());
        let t = doc.get_first_child().unwrap().get_first_child();
        assert_text("Test ^[not inline footnote", t);
    }

    {
        // This is a tricky one because the code span in the link text
        // includes the `]` (and doesn't need to be escaped). Therefore
        // inline footnote parsing has to do full link text parsing/inline parsing.
        // https://spec.commonmark.org/0.31.2/#link-text

        let doc = parser.parse(&arena, "^[test `bla]`]");
        let r#fn = find::<InlineFootnote>(doc);
        assert_text("test ", r#fn.get_first_child());
        let code = r#fn.get_first_child().unwrap().get_next().unwrap();
        assert_eq!(code.as_code().unwrap().get_literal(), "bla]");
    }

    {
        let doc = parser.parse(&arena, "^[with a [link](url)]");
        let r#fn = find::<InlineFootnote>(doc);
        assert_text("with a ", r#fn.get_first_child());
        let link = r#fn.get_first_child().unwrap().get_next().unwrap();
        assert_eq!(link.as_link().unwrap().get_destination(), "url");
    }
}

#[test]
fn source_positions() {
    let arena = Arena::new();
    let parser = Parser::builder()
        .extensions([&FootnotesExtension::create() as _])
        .include_source_spans(IncludeSourceSpans::BlocksAndInlines)
        .build();

    let doc = parser.parse(&arena, "Test [^foo]\n\n[^foo]: /url\n");
    let r#ref = find::<FootnoteReference>(doc);
    assert_eq!(*r#ref.get_source_spans(), [SourceSpan::of(0, 5, 5, 6)]);

    let def = find::<FootnoteDefinition>(doc);
    assert_eq!(*def.get_source_spans(), [SourceSpan::of(2, 0, 13, 12)]);
}

/// At the limit of open blocks, the last `>` of the second line is taken for the rest of a tab and expanded to spaces,
/// which makes the line's content longer than its span. commonmark-java throws an exception.
#[test]
fn source_positions_end_with_line() {
    let arena = Arena::new();
    let parser = Parser::builder()
        .extensions([&FootnotesExtension::create() as _])
        .max_open_block_parsers(4)
        .include_source_spans(IncludeSourceSpans::BlocksAndInlines)
        .build();

    let doc = parser.parse(&arena, "> > > [^1]: a\n> > >\t  *b*c");
    let paragraph = find::<FootnoteDefinition>(doc).get_first_child().unwrap();
    let [a, _, spaces, emphasis, c] = get_children(paragraph)[..] else {
        panic!("Expected five nodes");
    };
    assert_text("a", Some(a));
    assert_text("    \t  ", Some(spaces));
    assert_eq!(*spaces.get_source_spans(), [SourceSpan::of(1, 4, 18, 7)]);
    assert_text("b", emphasis.get_first_child());
    assert_eq!(*emphasis.get_source_spans(), [SourceSpan::of(1, 11, 25, 1)]);
    assert_text("c", Some(c));
    assert_eq!(*c.get_source_spans(), [SourceSpan::of(1, 12, 26, 0)]);
}

fn parse<'a>(arena: &'a Arena<'a>, source: &'a str) -> &'a Node<'a> {
    let parser = Parser::builder().extensions([&FootnotesExtension::create() as _]).build();
    parser.parse(arena, source)
}

#[track_caller]
fn find_definition<'a>(parent: &'a Node<'a>) -> &'a FootnoteDefinition {
    as_custom(find::<FootnoteDefinition>(parent)).unwrap()
}

#[track_caller]
fn find_reference<'a>(parent: &'a Node<'a>) -> &'a FootnoteReference {
    as_custom(find::<FootnoteReference>(parent)).unwrap()
}

#[track_caller]
fn find<'a, T: 'static>(parent: &'a Node<'a>) -> &'a Node<'a> {
    try_find::<T>(parent).unwrap()
}

fn try_find<'a, T: 'static>(parent: &'a Node<'a>) -> Option<&'a Node<'a>> {
    find_all::<T>(parent).first().copied()
}

fn find_all<'a, T: 'static>(parent: &'a Node<'a>) -> Vec<&'a Node<'a>> {
    let mut nodes = Vec::new();
    for node in get_children(parent) {
        if as_custom::<T>(node).is_some() {
            nodes.push(node);
        }
        nodes.extend(find_all::<T>(node));
    }
    nodes
}

#[track_caller]
fn assert_text(expected: &str, node: Option<&Node>) {
    assert_eq!(node.unwrap().as_text().unwrap().get_literal(), expected);
}
