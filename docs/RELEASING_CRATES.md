# Preparing and publishing releases

[Release](../.github/workflows/release.yml) runs [release-plz](https://release-plz.dev) with
[`release-plz.toml`](../release-plz.toml) on each push to `main`. While `main` has an unreleased `feat`, `fix`, `perf`
or breaking commit that changes the packaged files, release-plz keeps a release pull request open that sets the next
version and writes `CHANGELOG.md`. Commits of other types do not open one and go out with the next release. Merging the
release pull request publishes the crate to crates.io, tags it and creates the GitHub release. No other merge into
`main` publishes.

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

## Fixing an older version

Once `main` has moved to a newer commonmark-java minor, the only older version that still gets fixes is the one that the
latest JDK release includes. Its fixes are released from a branch, such as `release/0.22`. release-plz prepares no
release there, because it continues from the newest version on crates.io.

The first fix needs the branch, which a maintainer sets up:

1. In the repository settings, under Environments, `crates`, add `release/0.22` to the deployment branches.
2. Create `release/0.22` at the last commit of `main` whose `Cargo.toml` has a 0.22 version, and push it.

Each fix is then released in these steps:

1. If `main` needs the fix too, merge it there first.
2. Open a pull request into `release/0.22` that copies the fix with `git cherry-pick -x`. Its branch name must not start
   with `release-plz-`: the runs on `main` close or overwrite open pull requests from such branches.
3. In the same pull request, set the next patch version in `Cargo.toml` and `Cargo.lock`, and add its section to
   `CHANGELOG.md` above the previous version's, in the same format. The section lists every change on the branch since
   that version. The GitHub release takes its notes from there.
4. In the first such pull request, also change `[workspace]` in `release-plz.toml`, on this branch alone:
   - `release_always = true`, so that merging a pull request with a new version publishes it.
   - `git_release_latest = false`, so that GitHub keeps showing the newest version as the latest release.
5. Merge the pull request. [Release](../.github/workflows/release.yml) publishes the crate, tags it and creates the
   GitHub release. A merge that leaves the version alone publishes nothing.

## Publishing configuration

The GitHub `crates` environment permits deployments only from `main` and the release branches added to it. crates.io
trusted publishing uses OIDC with these settings:

- Repository owner: `robusta-rs`
- Repository name: `robusta-commonmark-java`
- Workflow filename: `release.yml`
- Environment: `crates`
