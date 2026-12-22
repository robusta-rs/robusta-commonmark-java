# AGENTS.md - AI Assistant Guide for robusta-commonmark-java

A Rust port of [commonmark-java](https://github.com/commonmark/commonmark-java)'s Markdown parser.
[docs/PORTING.md](./docs/PORTING.md) has the porting rules; the commonmark-java release it follows is pinned in
`Cargo.toml`, `[package.metadata.commonmark-java]`.
[docs/RELEASING_CRATES.md](./docs/RELEASING_CRATES.md#versioning) says which changes set the crate's version by hand.

## Testing

| Command      | Covers                                                                            |
| ------------ | --------------------------------------------------------------------------------- |
| `cargo test` | the tests                                                                         |
| `just ready` | the CI checks; needs a clean working tree (it starts with `git diff --exit-code`) |

First run: `just init` installs the dev tools.
