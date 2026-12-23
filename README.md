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

## Versioning

`robusta-commonmark-java` takes its minor version from the commonmark-java release it ports and keeps the patch number for itself.
The first release for commonmark-java 0.22.0 is `0.22.0`, and each later `0.22.x` fixes the port or picks up a commonmark-java patch release.
`Cargo.toml` names the exact commonmark-java release and commit in `[package.metadata.commonmark-java]`.

A breaking change to the crate's own API also bumps only the patch, so depend on an exact version, such as `=0.22.0`, to update by choice.

## License

BSD-2-Clause, as commonmark-java.
See [LICENSE](LICENSE).

The port includes code from autolink-java; its license is in [THIRD-PARTY-LICENSE](THIRD-PARTY-LICENSE).


*   item
