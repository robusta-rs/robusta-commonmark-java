# Porting guide: commonmark-java -> Rust

`robusta-commonmark-java` is a port of [commonmark-java](https://github.com/commonmark/commonmark-java) to Rust,
from commonmark-java at the release pinned in `Cargo.toml`, `[package.metadata.commonmark-java]`. Scope: what
commonmark-java needs to read Markdown into its node tree, the parser and the node classes, in commonmark-java itself
and in each extension that commonmark-java publishes. Not ported: the renderers.

The port is faithful: for the same text, it builds the same node tree as commonmark-java. Every Rust function should
be recognizable next to its Java original.

## Layout

One Rust file per Java source file, same base name in snake_case (`DocumentParser.java` -> `document_parser.rs`). The
file holds one function for each of the Java file's methods, in the methods' order, and each function does what its
method does.

## Naming

Method and field names are the snake_case of the Java name (`parseInlines` -> `parse_inlines`). Classes, interfaces
and enums keep their Java names (`DocumentParser`).

## Updating commonmark-java

A new commonmark-java release is ported by applying its changes since the pinned release, file by file, then moving
the pin to the new release's version and commit.
