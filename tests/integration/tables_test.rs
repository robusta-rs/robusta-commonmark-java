use robusta_commonmark_java::{
    Arena,
    ext::gfm::tables::{TableBlock, TableBody, TableCell, TableHead, TableRow, TablesExtension},
    node::{Node, SourceSpan},
    parser::{IncludeSourceSpans, Parser},
};

use crate::common::{
    html_renderer::HtmlRenderer,
    nodes::{as_custom, get_children},
    table_html_node_renderer,
};

#[test]
fn must_have_header_and_separator() {
    assert_rendering("Abc|Def", "<p>Abc|Def</p>\n");
    assert_rendering("Abc | Def", "<p>Abc | Def</p>\n");
}

#[test]
fn separator_must_be_one_or_more() {
    assert_rendering(
        "Abc|Def\n-|-",
        "<table>\n<thead>\n<tr>\n<th>Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n</table>\n",
    );
    assert_rendering(
        "Abc|Def\n--|--",
        "<table>\n<thead>\n<tr>\n<th>Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n</table>\n",
    );
}

#[test]
fn separator_must_not_contain_invalid_chars() {
    assert_rendering("Abc|Def\n |-a-|---", "<p>Abc|Def\n|-a-|---</p>\n");
    assert_rendering("Abc|Def\n |:--a|---", "<p>Abc|Def\n|:--a|---</p>\n");
    assert_rendering("Abc|Def\n |:--a--:|---", "<p>Abc|Def\n|:--a--:|---</p>\n");
}

#[test]
fn separator_can_have_leading_space_then_pipe() {
    assert_rendering(
        "Abc|Def\n |---|---",
        "<table>\n<thead>\n<tr>\n<th>Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n</table>\n",
    );
}

#[test]
fn separator_can_not_have_adjacent_pipes() {
    assert_rendering("Abc|Def\n---||---", "<p>Abc|Def\n---||---</p>\n");
}

#[test]
fn separator_needs_pipes() {
    assert_rendering("Abc|Def\n|--- ---", "<p>Abc|Def\n|--- ---</p>\n");
}

#[test]
fn one_head_no_body() {
    assert_rendering(
        "Abc|Def\n---|---",
        "<table>\n<thead>\n<tr>\n<th>Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n</table>\n",
    );
}

#[test]
fn one_column_one_head_no_body() {
    let expected = "<table>\n<thead>\n<tr>\n<th>Abc</th>\n</tr>\n</thead>\n</table>\n";
    assert_rendering("|Abc\n|---\n", expected);
    assert_rendering("|Abc|\n|---|\n", expected);
    assert_rendering("Abc|\n---|\n", expected);
    // Pipe required on separator
    assert_rendering("|Abc\n---\n", "<h2>|Abc</h2>\n");
    // Pipe required on head
    assert_rendering("Abc\n|---\n", "<p>Abc\n|---</p>\n");
}

#[test]
fn one_column_one_head_one_body() {
    let expected = "<table>\n<thead>\n<tr>\n<th>Abc</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td>1</td>\n</tr>\n</tbody>\n</table>\n";
    assert_rendering("|Abc\n|---\n|1", expected);
    assert_rendering("|Abc|\n|---|\n|1|", expected);
    assert_rendering("Abc|\n---|\n1|", expected);
    // Pipe required on separator
    assert_rendering("|Abc\n---\n|1", "<h2>|Abc</h2>\n<p>|1</p>\n");
}

#[test]
fn one_head_one_body() {
    assert_rendering(
        "Abc|Def\n---|---\n1|2",
        "<table>\n<thead>\n<tr>\n<th>Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td>1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n",
    );
}

#[test]
fn space_before_separator() {
    assert_rendering(
        "  |Abc|Def|\n  |---|---|\n  |1|2|",
        "<table>\n<thead>\n<tr>\n<th>Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td>1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n",
    );
}

#[test]
fn separator_must_not_have_less_parts_than_head() {
    assert_rendering("Abc|Def|Ghi\n---|---\n1|2|3", "<p>Abc|Def|Ghi\n---|---\n1|2|3</p>\n");
}

#[test]
fn padding() {
    assert_rendering(
        " Abc  | Def \n --- | --- \n 1 | 2 ",
        "<table>\n<thead>\n<tr>\n<th>Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td>1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n",
    );
}

#[test]
fn padding_with_code_block_indentation() {
    assert_rendering(
        "Abc|Def\n---|---\n    1|2",
        "<table>\n<thead>\n<tr>\n<th>Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td>1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n",
    );
}

#[test]
fn pipes_on_outside() {
    assert_rendering(
        "|Abc|Def|\n|---|---|\n|1|2|",
        "<table>\n<thead>\n<tr>\n<th>Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td>1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n",
    );
}

#[test]
fn pipes_on_outside_whitespace_after_header() {
    assert_rendering(
        "|Abc|Def| \n|---|---|\n|1|2|",
        "<table>\n<thead>\n<tr>\n<th>Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td>1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n",
    );
}

#[test]
fn pipes_on_outside_zero_length_headers() {
    // This is literally what someone has done IRL - it helped to expose
    // an issue with parsing the last header cell correctly
    assert_rendering(
        "||center header||\n-|-------------|-\n1|      2      |3",
        "<table>\n<thead>\n<tr>\n<th></th>\n<th>center header</th>\n<th></th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td>1</td>\n<td>2</td>\n<td>3</td>\n</tr>\n</tbody>\n</table>\n",
    );
}

#[test]
fn inline_elements() {
    assert_rendering(
        "*Abc*|Def\n---|---\n1|2",
        "<table>\n<thead>\n<tr>\n<th><em>Abc</em></th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td>1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n",
    );
}

#[test]
fn escaped_pipe() {
    assert_rendering(
        "Abc|Def\n---|---\n1\\|2|20",
        "<table>\n<thead>\n<tr>\n<th>Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td>1|2</td>\n<td>20</td>\n</tr>\n</tbody>\n</table>\n",
    );
}

#[test]
fn escaped_backslash() {
    // This is a bit weird in the GFM spec IMO. `1\\|2` looks like an escaped backslash, followed by a pipe
    // (so two cells). Instead, the `\|` is parsed as an escaped pipe first, so just a single cell. The inline
    // parser then gets `1\|2` which renders as `1|2`.
    assert_rendering(
        "Abc|Def\n---|---\n1\\\\|2",
        "<table>\n<thead>\n<tr>\n<th>Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td>1|2</td>\n<td></td>\n</tr>\n</tbody>\n</table>\n",
    );
}

#[test]
fn escaped_other() {
    // This is a tricky one. For \`, we don't want to remove the backslash when we parse the table, otherwise
    // inline parsing is wrong. So we have to be careful where we do/don't consume the backslash.
    assert_rendering(
        "Abc|Def\n---|---\n1|\\`not code`",
        "<table>\n<thead>\n<tr>\n<th>Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td>1</td>\n<td>`not code`</td>\n</tr>\n</tbody>\n</table>\n",
    );
}

#[test]
fn backslash_at_end() {
    assert_rendering(
        "Abc|Def\n---|---\n1|2\\",
        "<table>\n<thead>\n<tr>\n<th>Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td>1</td>\n<td>2\\</td>\n</tr>\n</tbody>\n</table>\n",
    );
}

#[test]
fn align_left() {
    assert_rendering(
        "Abc|Def\n:-|-\n1|2",
        "<table>\n<thead>\n<tr>\n<th align=\"left\">Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td align=\"left\">1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n",
    );
    assert_rendering(
        "Abc|Def\n:-|-\n1|2",
        "<table>\n<thead>\n<tr>\n<th align=\"left\">Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td align=\"left\">1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n",
    );
    assert_rendering(
        "Abc|Def\n:---|---\n1|2",
        "<table>\n<thead>\n<tr>\n<th align=\"left\">Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td align=\"left\">1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n",
    );
}

#[test]
fn align_right() {
    assert_rendering(
        "Abc|Def\n-:|-\n1|2",
        "<table>\n<thead>\n<tr>\n<th align=\"right\">Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td align=\"right\">1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n",
    );
    assert_rendering(
        "Abc|Def\n--:|--\n1|2",
        "<table>\n<thead>\n<tr>\n<th align=\"right\">Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td align=\"right\">1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n",
    );
    assert_rendering(
        "Abc|Def\n---:|---\n1|2",
        "<table>\n<thead>\n<tr>\n<th align=\"right\">Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td align=\"right\">1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n",
    );
}

#[test]
fn align_center() {
    assert_rendering(
        "Abc|Def\n:-:|-\n1|2",
        "<table>\n<thead>\n<tr>\n<th align=\"center\">Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td align=\"center\">1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n",
    );
    assert_rendering(
        "Abc|Def\n:--:|--\n1|2",
        "<table>\n<thead>\n<tr>\n<th align=\"center\">Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td align=\"center\">1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n",
    );
    assert_rendering(
        "Abc|Def\n:---:|---\n1|2",
        "<table>\n<thead>\n<tr>\n<th align=\"center\">Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td align=\"center\">1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n",
    );
}

#[test]
fn align_center_second() {
    assert_rendering(
        "Abc|Def\n---|:---:\n1|2",
        "<table>\n<thead>\n<tr>\n<th>Abc</th>\n<th align=\"center\">Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td>1</td>\n<td align=\"center\">2</td>\n</tr>\n</tbody>\n</table>\n",
    );
}

#[test]
fn align_left_with_spaces() {
    assert_rendering(
        "Abc|Def\n :--- |---\n1|2",
        "<table>\n<thead>\n<tr>\n<th align=\"left\">Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td align=\"left\">1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n",
    );
}

#[test]
fn alignment_marker_must_be_next_to_dashes() {
    assert_rendering("Abc|Def\n: ---|---", "<p>Abc|Def\n: ---|---</p>\n");
    assert_rendering("Abc|Def\n--- :|---", "<p>Abc|Def\n--- :|---</p>\n");
    assert_rendering("Abc|Def\n---|: ---", "<p>Abc|Def\n---|: ---</p>\n");
    assert_rendering("Abc|Def\n---|--- :", "<p>Abc|Def\n---|--- :</p>\n");
}

#[test]
fn body_can_not_have_more_columns_than_head() {
    assert_rendering(
        "Abc|Def\n---|---\n1|2|3",
        "<table>\n<thead>\n<tr>\n<th>Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td>1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n",
    );
}

#[test]
fn body_with_fewer_columns_than_head_results_in_empty_cells() {
    assert_rendering(
        "Abc|Def|Ghi\n---|---|---\n1|2",
        "<table>\n<thead>\n<tr>\n<th>Abc</th>\n<th>Def</th>\n<th>Ghi</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td>1</td>\n<td>2</td>\n<td></td>\n</tr>\n</tbody>\n</table>\n",
    );
}

#[test]
fn inside_block_quote() {
    assert_rendering(
        "> Abc|Def\n> ---|---\n> 1|2",
        "<blockquote>\n<table>\n<thead>\n<tr>\n<th>Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td>1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n</blockquote>\n",
    );
}

#[test]
fn table_with_lazy_continuation_line() {
    assert_rendering(
        "Abc|Def\n---|---\n1|2\nlazy",
        "<table>\n<thead>\n<tr>\n<th>Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td>1</td>\n<td>2</td>\n</tr>\n<tr>\n<td>lazy</td>\n<td></td>\n</tr>\n\
         </tbody>\n</table>\n",
    );
}

#[test]
fn issue142() {
    assert_rendering(
        "||Alveolar|Bilabial\n|:--|:-:|:-:\n|**Plosive**|t, d|b\n|**Tap**|ɾ|",
        "<table>\n<thead>\n<tr>\n\
         <th align=\"left\"></th>\n<th align=\"center\">Alveolar</th>\n<th align=\"center\">Bilabial</th>\n</tr>\n\
         </thead>\n\
         <tbody>\n<tr>\n<td align=\"left\"><strong>Plosive</strong></td>\n<td align=\"center\">t, d</td>\n<td align=\"center\">b</td>\n</tr>\n\
         <tr>\n<td align=\"left\"><strong>Tap</strong></td>\n<td align=\"center\">ɾ</td>\n<td align=\"center\"></td>\n</tr>\n\
         </tbody>\n</table>\n",
    );
}

#[test]
fn dangling_pipe() {
    assert_rendering(
        "Abc|Def\n---|---\n1|2\n|",
        "<table>\n<thead>\n<tr>\n<th>Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td>1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n<p>|</p>\n",
    );
    assert_rendering(
        "Abc|Def\n---|---\n1|2\n  |  ",
        "<table>\n<thead>\n<tr>\n<th>Abc</th>\n<th>Def</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td>1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n<p>|</p>\n",
    );
}

#[test]
fn interrupts_paragraph() {
    assert_rendering(
        "text\n|a  |\n|---|\n|b  |",
        "<p>text</p>\n<table>\n<thead>\n<tr>\n<th>a</th>\n</tr>\n</thead>\n\
         <tbody>\n<tr>\n<td>b</td>\n</tr>\n</tbody>\n</table>\n",
    );
}

#[test]
fn column_width_is_recorded() {
    let arena = Arena::new();
    let parser = Parser::builder().extensions([&TablesExtension::create() as _]).build();
    let document = parser.parse(&arena, "Abc|Def\n-----|---\n1|2");

    let head = document.get_first_child().and_then(Node::get_first_child).unwrap();
    let widths: Vec<_> = get_children(head.get_first_child().unwrap())
        .into_iter()
        .map(|cell| as_custom::<TableCell>(cell).unwrap().get_width())
        .collect();
    assert_eq!(widths, [5, 3]);
}

#[test]
#[should_panic(
    expected = "Aborting parsing because maximum number of cells reached (max_cells = 6)"
)]
fn errors_when_max_cells_limit_exceeded() {
    let extension = TablesExtension::builder().max_cells(Some(6)).build();
    let parser = Parser::builder().extensions([&extension as _]).build();
    // Note that even omitted cells count towards the limit as they result in an empty cell
    parser.parse(&Arena::new(), " A|B|C\n-|-|-\n1|2\nbad");
}

#[test]
fn source_spans() {
    let arena = Arena::new();
    let parser = Parser::builder()
        .extensions([&TablesExtension::create() as _])
        .include_source_spans(IncludeSourceSpans::BlocksAndInlines)
        .build();
    let document = parser.parse(&arena, "Abc|Def\n---|---\n|1|2\n 3|four|\n|||\n");

    let block = document.get_first_child().unwrap();
    assert!(as_custom::<TableBlock>(block).is_some());
    assert_spans(block, &[(0, 0, 0, 7), (1, 0, 8, 7), (2, 0, 16, 4), (3, 0, 21, 8), (4, 0, 30, 3)]);

    let head = block.get_first_child().unwrap();
    assert!(as_custom::<TableHead>(head).is_some());
    assert_spans(head, &[(0, 0, 0, 7)]);

    assert_row_spans(head.get_first_child().unwrap(), (0, 0, 0, 7), [(0, 0, 0, 3), (0, 4, 4, 3)]);

    let body = block.get_last_child().unwrap();
    assert!(as_custom::<TableBody>(body).is_some());
    assert_spans(body, &[(2, 0, 16, 4), (3, 0, 21, 8), (4, 0, 30, 3)]);

    let [body_row1, body_row2, body_row3] = get_children(body)[..] else {
        panic!("Expected three rows");
    };
    assert_row_spans(body_row1, (2, 0, 16, 4), [(2, 1, 17, 1), (2, 3, 19, 1)]);
    assert_row_spans(body_row2, (3, 0, 21, 8), [(3, 1, 22, 1), (3, 3, 24, 4)]);

    assert_spans(body_row3, &[(4, 0, 30, 3)]);
    assert_spans(body_row3.get_first_child().unwrap(), &[]);
    assert_spans(body_row3.get_last_child().unwrap(), &[]);
}

#[test]
fn source_spans_when_interrupting() {
    let arena = Arena::new();
    let parser = Parser::builder()
        .extensions([&TablesExtension::create() as _])
        .include_source_spans(IncludeSourceSpans::BlocksAndInlines)
        .build();
    let document = parser.parse(&arena, "a\nbc\n|de|\n|---|\n|fg|");

    let paragraph = document.get_first_child().unwrap();
    let [text, soft_line_break, text2] = get_children(paragraph)[..] else {
        panic!("Expected three nodes");
    };
    assert_eq!(text.as_text().unwrap().get_literal(), "a");
    assert!(soft_line_break.as_soft_line_break().is_some());
    assert_eq!(text2.as_text().unwrap().get_literal(), "bc");

    assert_spans(paragraph, &[(0, 0, 0, 1), (1, 0, 2, 2)]);

    let table = document.get_last_child().unwrap();
    assert!(as_custom::<TableBlock>(table).is_some());
    assert_spans(table, &[(2, 0, 5, 4), (3, 0, 10, 5), (4, 0, 16, 4)]);
}

/// Spans in a cell are too far left after an escaped pipe, here so far that the last one starts at the `\0`, whose
/// replacement is longer than it.
#[test]
fn source_spans_with_escaped_pipes_and_null_character() {
    let arena = Arena::new();
    let parser = Parser::builder()
        .extensions([&TablesExtension::create() as _])
        .include_source_spans(IncludeSourceSpans::BlocksAndInlines)
        .build();
    let document = parser.parse(&arena, "|a|\n|-|\n|\\|\\|\\|\\|\\|\\|\0`a`x|\n");

    let body = document.get_first_child().and_then(Node::get_last_child).unwrap();
    let cell = body.get_first_child().and_then(Node::get_first_child).unwrap();
    assert_spans(cell, &[(2, 1, 9, 17)]);
    let [text1, code, text2] = get_children(cell)[..] else {
        panic!("Expected three nodes");
    };
    assert_spans(text1, &[(2, 1, 9, 9)]);
    assert_spans(code, &[(2, 10, 18, 3)]);
    assert_spans(text2, &[(2, 13, 21, 1)]);
}

/// Asserts the source spans of a row, and of each cell and the text in it.
#[track_caller]
fn assert_row_spans<'a>(
    row: &'a Node<'a>,
    expected: (usize, usize, usize, usize),
    expected_cells: [(usize, usize, usize, usize); 2],
) {
    assert!(as_custom::<TableRow>(row).is_some());
    assert_spans(row, &[expected]);
    let cells = get_children(row);
    assert_eq!(cells.len(), expected_cells.len());
    for (cell, expected_cell) in cells.into_iter().zip(expected_cells) {
        assert!(as_custom::<TableCell>(cell).is_some());
        assert_spans(cell, &[expected_cell]);
        assert_spans(cell.get_first_child().unwrap(), &[expected_cell]);
    }
}

#[track_caller]
fn assert_spans<'a>(node: &'a Node<'a>, expected: &[(usize, usize, usize, usize)]) {
    let expected: Vec<_> = expected
        .iter()
        .map(|(line, column, input, length)| SourceSpan::of(*line, *column, *input, *length))
        .collect();
    assert_eq!(*node.get_source_spans(), *expected);
}

#[track_caller]
fn assert_rendering(source: &str, expected: &str) {
    let arena = Arena::new();
    let parser = Parser::builder().extensions([&TablesExtension::create() as _]).build();
    let renderer = HtmlRenderer {
        custom_node_renderer: Some(table_html_node_renderer::render),
        ..HtmlRenderer::default()
    };
    assert_eq!(renderer.render(parser.parse(&arena, source)), expected, "{source:?}");
}
