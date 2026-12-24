# Preparing and publishing releases

[Release](../.github/workflows/release.yml) runs [release-plz](https://release-plz.dev) with
[`release-plz.toml`](../release-plz.toml) on each push to `main`. While `main` has an unreleased `feat`, `fix`, `perf`
or breaking commit that changes the packaged files, release-plz keeps a release pull request open that sets the next
version and writes `CHANGELOG.md`. Commits of other types do not open one and go out with the next release. Merging the
release pull request publishes the crate to crates.io, tags it and creates the GitHub release. No other merge publishes.

## Versioning

Versions follow the commonmark-java release pinned in `Cargo.toml`, `[package.metadata.commonmark-java]`: the crate
takes commonmark-java's minor and keeps the patch number for itself.

| Event                        | commonmark-java pin | Version  | Set by      |
| ---------------------------- | ------------------- | -------- | ----------- |
| commonmark-java 0.22.0       | `0.22.0`            | `0.22.0` | hand        |
| Fix to the port              | `0.22.0`            | `0.22.1` | release-plz |
| Breaking change to the API   | `0.22.0`            | `0.22.2` | hand        |
| commonmark-java patch 0.22.1 | `0.22.1`            | `0.22.3` | release-plz |
| commonmark-java 0.23.0       | `0.23.0`            | `0.23.0` | hand        |

- The pull request that moves the pin to a new minor sets the version too, in `Cargo.toml` and `Cargo.lock`.
- The commit that moves the pin is a `feat` or a `fix`, so that it leads to a release. It names the commonmark-java
  release in its title, since the release notes are built from commit titles.
- release-plz would bump the minor for a commit marked as breaking (`!` or a `BREAKING CHANGE` footer). It keeps a
  version that is not released yet, so the pull request with the breaking change sets the next patch itself, unless
  `main` already has an unreleased version.

## Publishing configuration

The GitHub `crates` environment permits deployments only from `main`. crates.io trusted publishing uses OIDC with these
settings:

- Repository owner: `robusta-rs`
- Repository name: `robusta-commonmark-java`
- Workflow filename: `release.yml`
- Environment: `crates`
