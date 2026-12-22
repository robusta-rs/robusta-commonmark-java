# robusta-commonmark-java

This is a Rust port of [commonmark-java](https://github.com/commonmark/commonmark-java), the Markdown parser that the JDK includes and that javadoc reads Markdown documentation comments with.

For the same text, `robusta-commonmark-java` builds the same node tree as commonmark-java.

How it is ported is in [docs/PORTING.md](./docs/PORTING.md).

## Example

```rust
use robusta_commonmark_java::{Arena, parser::Parser};

let arena = Arena::new();
let parser = Parser::builder().build();
let document = parser.parse(&arena, "This is *Markdown*");

let paragraph = document.get_first_child().unwrap();
let text = paragraph.get_first_child().unwrap().as_text().unwrap();
assert_eq!(text.get_literal(), "This is ");
```

## License

BSD-2-Clause, as commonmark-java.
See [LICENSE](LICENSE).

The port includes code from autolink-java; its license is in [THIRD-PARTY-LICENSE](THIRD-PARTY-LICENSE).
