# Contributing to tango-rust

Thanks for taking the time to contribute! `tango-rust` is the official Rust SDK for the [Tango API](https://makegov.com). It's deliberately small, idiomatic, and aligned with its sibling SDKs ([`tango-go`](https://github.com/makegov/tango-go), [`tango-node`](https://github.com/makegov/tango-node), and [`tango-python`](https://github.com/makegov/tango-python)).

## Ground rules

- The public API is stable. Breaking changes ship in major releases (minor releases while the crates are 0.x), not patches.
- New endpoints should land alongside their typed input/output structs and at least one example.
- Rustdoc on every public item (types, traits, functions, modules).
- No new external runtime dependencies without a discussion in an issue first.

## Local development

You'll need Rust 1.80+ (matches `rust-version` in the workspace `Cargo.toml`) and [`just`](https://github.com/casey/just) on your PATH. `rustfmt` and `clippy` come bundled with the toolchain via `rust-toolchain.toml`.

```bash
git clone https://github.com/makegov/tango-rust.git
cd tango-rust
just test     # unit tests
just lint     # cargo clippy --workspace --all-features -- -D warnings
just ci       # fmt-check + lint + test (matches CI)
```

Run `just` with no arguments to see the full list of recipes.

### Git hooks (optional but recommended)

`.pre-commit-config.yaml` ships hooks that mirror what CI runs. We use [`uv`](https://docs.astral.sh/uv/) to manage [`pre-commit`](https://pre-commit.com/):

```bash
brew install uv          # if you don't already have it
just hooks               # uv tool install pre-commit + register both hooks
```

Once installed:

- **pre-commit:** `cargo fmt --check`, `cargo check`, end-of-file + trailing-whitespace cleanup (fast).
- **pre-push:** `cargo clippy --workspace --all-targets -- -D warnings` (catches what CI catches, before you push).

Hooks are entirely opt-in — skip the setup and commits/pushes are unaffected. CI still catches everything.

### Coverage

Coverage runs via [`cargo-llvm-cov`](https://github.com/taiki-e/cargo-llvm-cov). Install it once with `cargo install cargo-llvm-cov`, then:

```bash
just cover       # generates lcov.info
just cover-html  # generates target/llvm-cov/html/index.html
```

### Integration tests

Integration tests are marked `#[ignore]` so they don't fire in normal `cargo test`. They live in the per-crate `tests/` directories and hit the live Tango API. They require `TANGO_API_KEY` in your environment.

```bash
TANGO_API_KEY=... just integration
```

## Branch and commit conventions

- Branch from `main`. Branch names: `<type>/<short-description>` (e.g. `feat/idv-subresources`, `fix/retry-jitter`).
- Use [Conventional Commits](https://www.conventionalcommits.org/) for commit messages. Common types: `feat`, `fix`, `chore`, `docs`, `refactor`, `test`.
- Reference the relevant issue in the body (e.g. `Closes #42`).

## Pull request checklist

- [ ] `just ci` is green locally.
- [ ] New public items have rustdoc comments.
- [ ] A changelog fragment, `changelog.d/<branch>.md`, describes the change (see [Changelog fragments](#changelog-fragments)).
- [ ] If the change is user-facing, `docs/` and `README.md` are updated.
- [ ] No new external runtime dependencies (or you've gotten a thumbs-up in an issue first).

## Changelog fragments

Don't edit `CHANGELOG.md`. Add your entry as a file of its own, `changelog.d/<branch>.md`, named after your branch with each `/` turned into `-` (`fix/retry-jitter` writes `changelog.d/fix-retry-jitter.md`). MakeGov's `mgt changelog new` writes it for you; by hand works just as well. [`changelog.d/README.md`](changelog.d/README.md) has the format, and the `Changelog check` job fails a PR that changes code without one. When the PR merges, its bullets move into `## [Unreleased]`.

## Releasing

A merge releases when its PR carries a version label:

| Label | Use it for |
| --- | --- |
| `version:patch` | Fixes and other changes that don't touch the public API. |
| `version:minor` | New public API. While the crates are 0.x, a breaking change is a `version:minor` too. |
| `version:major` | A breaking change from 1.0 on. |
| `skip version` | Keeps the PR out of the release tally, whatever else it carries. |

On every merge to `main`, `.github/workflows/version.yml` folds the changelog fragments. If any PR merged since the last `v*` tag carries a version label, it takes the largest, moves the workspace version and every file that tracks it in lockstep (`scripts/bump_version.py`), runs the tests, turns `## [Unreleased]` into the new version's section, commits, tags `vX.Y.Z`, creates the GitHub Release, and starts `.github/workflows/release.yml`, which publishes the three crates to crates.io (`makegov-tango-webhooks`, then `makegov-tango-derive`, then `makegov-tango`, which depends on it). An unlabeled merge never releases; its entry waits under `## [Unreleased]` for the next labeled one.

To cut a release without a new merge, run the `auto-release` workflow from the Actions tab, or:

```bash
gh workflow run version.yml -f version_type=patch   # or minor, major; auto reads the labels
```

If publishing fails after the tag exists, rerun just the publish with `gh workflow run release.yml --ref vX.Y.Z`. Use `just release-check` to dry-run the publish flow locally.

## Reporting issues

Bug? Feature request? Use the templates in `.github/ISSUE_TEMPLATE/`. For security issues, see [SECURITY.md](SECURITY.md) — do **not** open a public issue.
