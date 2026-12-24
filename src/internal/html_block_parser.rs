use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::LazyLock,
};

use regex::Regex;

use crate::{
    Arena,
    node::{HtmlBlock, Node},
    parser::{
        SourceLine,
        block::{
            AbstractBlockParser, BlockContinue, BlockParserFactory, BlockStart, MatchedBlockParser,
            ParserState,
        },
    },
};

use super::block_content::BlockContent;

type Pattern = LazyLock<Regex>;

macro_rules! pattern {
    ($($pattern:expr),+) => {
        LazyLock::new(|| Regex::new(concat!($($pattern),+)).expect("valid pattern"))
    };
}

// `\s` and `$` as Java matches them: `\s` is ASCII, and `$` also matches before a line terminator at the end. The `\n`
// and `\r` that Java counts as line terminators are never in a line.
macro_rules! s {
    () => {
        r"[ \t\x0B\x0C]"
    };
}
macro_rules! end {
    () => {
        r"[\x{85}\x{2028}\x{2029}]?$"
    };
}

macro_rules! tagname {
    () => {
        "[A-Za-z][A-Za-z0-9-]*"
    };
}
macro_rules! attribute {
    () => {
        concat!("(?:", s!(), "+", "[a-zA-Z_:][a-zA-Z0-9:._-]*", attributevaluespec!(), "?)")
    };
}
macro_rules! attributevaluespec {
    () => {
        concat!("(?:", s!(), "*=", s!(), "*", r#"(?:[^"'=<>`\x00-\x20]+|'[^']*'|"[^"]*")"#, ")")
    };
}
macro_rules! opentag {
    () => {
        concat!("<", tagname!(), attribute!(), "*", s!(), "*/?>")
    };
}
macro_rules! closetag {
    () => {
        concat!("</", tagname!(), s!(), "*[>]")
    };
}

/// The opening and closing pattern of the block types 1 to 7. The types without a closing pattern are terminated by a
/// blank line.
static BLOCK_PATTERNS: [(Pattern, Option<Pattern>); 7] = [
    (
        pattern!("^<(?i-u:script|pre|style|textarea)(?:", s!(), "|>|", end!(), ")"),
        Some(pattern!("</(?i-u:script|pre|style|textarea)>")),
    ),
    (pattern!("^<!--"), Some(pattern!("-->"))),
    (pattern!("^<[?]"), Some(pattern!(r"\?>"))),
    (pattern!("^<![A-Za-z]"), Some(pattern!(">"))),
    (pattern!(r"^<!\[CDATA\["), Some(pattern!(r"\]\]>"))),
    (
        pattern!(
            "^</?(?i-u:",
            "address|article|aside|",
            "base|basefont|blockquote|body|",
            "caption|center|col|colgroup|",
            "dd|details|dialog|dir|div|dl|dt|",
            "fieldset|figcaption|figure|footer|form|frame|frameset|",
            "h1|h2|h3|h4|h5|h6|head|header|hr|html|",
            "iframe|",
            "legend|li|link|",
            "main|menu|menuitem|",
            "nav|noframes|",
            "ol|optgroup|option|",
            "p|param|",
            "search|section|summary|",
            "table|tbody|td|tfoot|th|thead|title|tr|track|",
            "ul",
            ")(?:",
            s!(),
            "|[/]?[>]|",
            end!(),
            ")"
        ),
        None,
    ),
    (pattern!("^(?:", opentag!(), "|", closetag!(), ")", s!(), "*", end!()), None),
];

pub struct HtmlBlockParser<'a> {
    arena: &'a Arena<'a>,
    block: &'a Node<'a>,
    closing_pattern: Option<&'static Regex>,

    finished: Cell<bool>,
    content: RefCell<BlockContent>,
}

impl<'a> HtmlBlockParser<'a> {
    fn new(arena: &'a Arena<'a>, closing_pattern: Option<&'static Regex>) -> Self {
        Self {
            arena,
            block: arena.alloc(HtmlBlock::default()),
            closing_pattern,
            finished: Cell::new(false),
            content: RefCell::default(),
        }
    }
}

impl<'a> AbstractBlockParser<'a> for HtmlBlockParser<'a> {
    fn get_block(&self) -> &'a Node<'a> {
        self.block
    }

    fn try_continue(&self, state: &dyn ParserState<'a>) -> Option<BlockContinue> {
        if self.finished.get() {
            return BlockContinue::none();
        }

        // Blank line ends type 6 and type 7 blocks
        if state.is_blank() && self.closing_pattern.is_none() {
            BlockContinue::none()
        } else {
            BlockContinue::at_index(state.get_index())
        }
    }

    fn add_line(&self, line: SourceLine<'a>) {
        self.content.borrow_mut().add(line.get_content());

        if self
            .closing_pattern
            .is_some_and(|closing_pattern| closing_pattern.is_match(line.get_content()))
        {
            self.finished.set(true);
        }
    }

    fn close_block(&self) {
        let block = self.block.as_html_block().expect("created as an HTML block");
        block.set_literal(self.arena.alloc_str(self.content.take().get_string()));
    }
}

pub struct Factory;

impl BlockParserFactory for Factory {
    fn try_start<'a>(
        &self,
        state: &dyn ParserState<'a>,
        matched_block_parser: &dyn MatchedBlockParser<'a>,
    ) -> Option<BlockStart<'a>> {
        let next_non_space = state.get_next_non_space_index();
        let line = state.get_line().get_content();

        if state.get_indent() < 4 && line.as_bytes()[next_non_space] == b'<' {
            for (i, (opener, closer)) in BLOCK_PATTERNS.iter().enumerate() {
                let block_type = i + 1;
                // Type 7 can not interrupt a paragraph (not even a lazy one)
                if block_type == 7
                    && (matched_block_parser
                        .get_matched_block_parser()
                        .get_block()
                        .as_paragraph()
                        .is_some()
                        || state.get_active_block_parser().can_have_lazy_continuation_lines())
                {
                    continue;
                }
                if opener.is_match(&line[next_non_space..]) {
                    let block_parser = HtmlBlockParser::new(state.arena(), closer.as_deref());
                    return Some(
                        BlockStart::of(vec![Rc::new(block_parser)]).at_index(state.get_index()),
                    );
                }
            }
        }
        BlockStart::none()
    }
}
