### Fixed

- **The README and webhooks guide install pins read `0.3`**, which keeps Cargo on 0.3.x; they now pin `0.4`, and the release workflow moves them with every version.

### Internal / Infra

- **Releases cut on a labeled merge**: `version.yml` moves every version source in lockstep through `scripts/bump_version.py`, then tags, releases, and starts `release.yml`, which now only publishes to crates.io and runs on dispatch (see `CONTRIBUTING.md`).
- **Changelog fragments**: a PR adds `changelog.d/<branch>.md` instead of editing `CHANGELOG.md`, and the `Changelog check` job enforces it.
- **`docs-dispatch.yml` notifies makegov/docs through an AWS Lambda over GitHub OIDC**, so the repo no longer holds a GitHub App credential.
