# Porting guide: commonmark-java -> Rust

`robusta-commonmark-java` is a port of [commonmark-java](https://github.com/commonmark/commonmark-java) to Rust,
from commonmark-java at the release pinned in `Cargo.toml`, `[package.metadata.commonmark-java]`. Scope: what
commonmark-java needs to read Markdown into its node tree, the parser and the node classes, in commonmark-java itself
and in each extension that commonmark-java publishes. Not ported: the renderers.

The port is faithful: for the same text, it builds the same node tree as commonmark-java. Every Rust function should
be recognizable next to its Java original.

## Layout

One Rust file per Java source file, same base name in snake_case (`DocumentParser.java` -> `document_parser.rs`). The
file holds one function for each of the Java file's methods, in the methods' order, except that the methods of an
interface are together in its `impl` block. Each function does what its method does. A Java method that only serves the
renderers is left out, and so is such a parameter, like the titles in `AlertsExtension.Builder`.

| commonmark-java, `commonmark/src/main/java/org/commonmark/` | Port                                                   |
| ----------------------------------------------------------- | ------------------------------------------------------ |
| `Extension.java`                                            | `src/extension.rs`                                     |
| `node/`                                                     | `src/node/`                                            |
| `text/`                                                     | `src/text/`                                            |
| `parser/`                                                   | `src/parser/`                                          |
| `internal/`                                                 | `src/internal/`                                        |
| `renderer/`, `internal/renderer/`                           | not ported                                             |
| `package-info.java`, `module-info.java`                     | the documentation and `pub mod` items of each `mod.rs` |

An extension is in the module that its Java package names: `commonmark-ext-gfm-tables` is ported to
`src/ext/gfm/tables/`.

`commonmark-ext-autolink` finds links with [autolink-java](https://github.com/robinst/autolink-java), at the version
that its `pom.xml` names. What it uses of that library is ported by the same rules to `src/ext/autolink/nibor/`: finding
URLs, `www` addresses, and email addresses whose domain has a dot. The crate
[linkify](https://github.com/robinst/linkify), by the same author, finds other links than autolink-java.

`parser/block/AbstractBlockParserFactory.java` declares no methods and has no Rust file: implement
`BlockParserFactory`. `Escaping.escapeHtml` and `Escaping.percentEncodeUrl` only serve the renderers.
`src/internal/util/entities.txt` is commonmark-java's own file. `src/arena.rs` has no Java original.

## Naming

Method and field names are the snake_case of the Java name (`parseInlines` -> `parse_inlines`). Classes, interfaces
and enums keep their Java names (`DocumentParser`).

Rust has no overloading. The first overload keeps the name, and the others add what sets them apart:

| Java                                                | Rust                                              |
| --------------------------------------------------- | ------------------------------------------------- |
| `Scanner.next()`, `next(char)`, `next(String)`      | `next`, `next_char`, `next_str`                   |
| `Scanner.find(char)`, `find(CharMatcher)`           | `find`, `find_matcher`                            |
| `Scanner.matchMultiple(char)`, `match(CharMatcher)` | `match_multiple`, `match_` (`match` is a keyword) |
| `SourceLines.of(SourceLine)`, `of(List)`            | `of`, `of_lines`                                  |
| `SourceSpan.subSpan(int)`, `subSpan(int, int)`      | `sub_span`, `sub_span_to`                         |
| `DocumentParser.parse(String)`, `parse(Reader)`     | `parse`, `parse_reader`                           |
| `Visitor.visit(Text)`, ...                          | `visit_text`, ...                                 |

A public nested class or interface keeps its name too, in the module of the outer one (`Parser.Builder` ->
`parser::Builder`). Where such names clash, the outer name goes in front (`FrontMatterParser.Factory` ->
`FrontMatterParserFactory`).

## Types

- **Nodes** are `&'a Node<'a>`, allocated in an `Arena<'a>` that takes the place of Java's heap. Their fields are cells,
  so a node is changed through a shared reference, as in Java. `==` on nodes is identity. A method that creates nodes
  gets the arena as a parameter or from its state's `arena()`.
- **Node classes** are the variants of `NodeData`, which holds what the class adds to `Node`. `arena.alloc(Text::new(s))`
  is `new Text(s)`, `node.as_text()` is the cast, and matching on `node.data()` is `instanceof`. The fields of the
  abstract `ListBlock` are embedded in `BulletList` and `OrderedList`. A method that looks at the node's relatives, like
  `Alert.hasBody()`, gets the node as a parameter.
- **`CustomBlock` and `CustomNode`** are traits, so that extensions can add node classes. `downcast_ref` on the node's
  `dyn Any` is the cast.
- **An abstract class that implements an interface** is a second trait with a blanket implementation of the first:
  implement `AbstractBlockParser` to get `BlockParser`, and `AbstractVisitor` to get `Visitor`.
- **`Span` and `LinkSpan`** of autolink-java are the `Span` enum, and matching on it is `instanceof LinkSpan`.
- **Block parsers** are shared (`Rc`) between the list of open ones and the list of all, so their methods take `&self`.
  `as_list_block_parser` and `as_paragraph_parser` stand for the two `instanceof` checks on them.
- **`DefinitionMap<D>`** holds nodes, and a `TypeId` takes the place of the `Class<D>`: `getDefinition(D.class, label)`
  is `get_definition(TypeId::of::<D>(), label)`, which returns the node.
- **`null`** is `Option`, and so is a `-1` that means "none".
- **`Set<Character>`** of trigger characters or link markers is a slice of `char`.
- **`LinkedHashMap`** is `IndexMap` with `FxBuildHasher`, which keeps the order of insertion too.
- **`Closeable`** has no `close`: dropping the value closes it.
- **An exception for a wrong argument or configuration** is a panic, and so is the one for a table with more cells than
  `max_cells` allows. `parse_reader` returns an `io::Result`.
- **`Integer.MAX_VALUE`** that means "no limit" is `usize::MAX`.
- **`Set<Class<? extends Block>>`** in `Builder.enabledBlockTypes` is the `BlockType` enum, so there is no unknown class
  to reject.

## Text

- Indexes, and the columns, input indexes and lengths of source spans, are UTF-8 **bytes**, where commonmark-java counts
  UTF-16 code units. They are the same for ASCII. `Scanner` steps by `char`, so it never stops between two halves of a
  surrogate pair.
- What decides the tree still counts as Java does: the 999 characters of a link label and the columns of
  `ParserState.getColumn()` are UTF-16 code units.
- Java's regular expressions match `\s`, `\w` and case-insensitive letters in ASCII only, `$` also before a final line
  terminator, and `.` no line terminator, of which Java has more than `\n`. The Rust patterns spell that out.
- A possessive quantifier (`*+`), which keeps Java from overflowing the stack, is a plain one: the `regex` crate has
  none, needs none, and matches the same text here.

## Exceptions

The port builds a different tree in these cases only:

- A front matter value that is only a `'` or a `"` stays as it is. commonmark-java throws an exception.
- Without source spans, commonmark-java adds a `null` to the spans of a `TableBody` for each of its rows. The port adds
  nothing.
- On some texts that commonmark-java parses without source spans, it throws an exception with them. The port builds the
  same tree as without them. There are two causes:
  - A custom block parser replaces more lines than the paragraph has after a link reference definition. An example is a
    block parser that starts at `%` and calls `replace_paragraph_lines(usize::MAX)`:

    ```text
    [a]: /u
    %
    ```

    The port has the fix from commonmark-java's
    [`a1f1656f`](https://github.com/commonmark/commonmark-java/commit/a1f1656fbfd525d8c11059f36ea2d4c1008518d7), with its
    tests. This exception ends with the first release that contains that commit.
  - With the source spans of inline nodes, a line's content is longer than its span, because it starts with the rest of a
    tab, expanded to spaces. An example, where `→` is a tab, is this text with the footnotes extension and
    `max_open_block_parsers(4)`, where commonmark-java and the port take the last `>` for such a tab:

    ```text
    > > > [^1]: a
    > > >→  b
    ```

    `Scanner::get_source` ends the span of a text from a single line at the end of the line's span.

Which characters are punctuation, and how the letters of a link label fold, follows the Unicode version of the crates
and of Rust, as it follows the JDK's in commonmark-java.

On a lazy continuation line, commonmark-java starts the span of a nested block at the column that the block had on an
earlier line, or where the line continues the open blocks, whichever comes first. The port does the same, but in bytes,
so when a footnote label before the block has a character that is not ASCII, or U+0000, that span can differ from
commonmark-java's.

In a table cell, commonmark-java counts the spans of inline nodes on the cell's content, where an escaped pipe is one
character shorter than in the line. The port does the same, but in bytes, so when the cell also has a character that is
not ASCII, or U+0000, a span after the escaped pipe can differ from commonmark-java's.

Where the content of a line starts with the rest of a tab, expanded to spaces, as in a table row after `>` and a tab,
commonmark-java counts the spans of table cells and inline nodes on that content, so they can be off from where the
nodes are in the line. The port does the same, but in bytes, so when the line also has a character that is not ASCII, or
U+0000, they can differ from commonmark-java's.

When the autolink extension splits a text, commonmark-java counts the spans of the parts on the text's literal, which
differs from the source where that has an entity or a backslash escape. The port does the same, but in bytes, so when
such a literal also has a character that is not ASCII, or when it has U+0000, the spans of the parts can differ from
commonmark-java's.

## Tests

`tests/integration/` has one file per commonmark-java test class that tests parsing. Where a class renders to HTML, the
test does so with `common/html_renderer.rs`. Tests of internal classes are in the ported file itself.

The examples in `tests/fixtures/` are commonmark-java's copies of `spec.txt` from
[commonmark-spec](https://github.com/commonmark/commonmark-spec) and of `test/regression.txt` from
[cmark](https://github.com/commonmark/cmark) and [commonmark.js](https://github.com/commonmark/commonmark.js), and of
`test/spec.txt` from [cmark-gfm](https://github.com/github/cmark-gfm) (`gfm-spec.txt`). They are licensed as stated in
those repositories. `alerts-spec.txt` is commonmark-java's own.

`tree_dump_test.rs` compares node trees, attributes and source spans included, with those of commonmark-java for each
example, of `gfm-spec.txt` only for the table and strikethrough examples. `tools/oracle/tree_dump/TreeDump.java` prints
commonmark-java's trees. To write them again, which needs JDK 17 or later:

```bash
tools/oracle/tree_dump/run.sh path/to/commonmark-java # a clone, at the pinned commit
```

## Updating commonmark-java

A new commonmark-java release is ported by applying its changes since the pinned release, file by file, then moving
the pin to the new release's version and commit, setting the [crate's version](RELEASING_CRATES.md#versioning) for a new
minor, and writing the trees in `tests/fixtures/` again. When the new release uses a newer autolink-java, its changes
are ported too, and the commits in `src/ext/autolink/nibor/mod.rs` are moved.
