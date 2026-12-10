# Changelog fragments

Each PR adds its changelog entry here as one file instead of editing the changelog. When the PR merges, a bot moves the entry into `CHANGELOG.md` under `## [Unreleased]` and deletes the file.

🚨 Keep this README. It is what tells the changelog check and MakeGov's tooling that this folder takes fragments. Git drops an empty folder, so without it the repo silently goes back to editing the changelog directly.

## Writing one

Name the file after your branch with each `/` turned into `-`: branch `fix/retry-jitter` writes `fix-retry-jitter.md`. MakeGov's `mgt changelog new` creates it; writing it by hand works just as well.

```markdown
### Fixed

- **What changed, in bold**: why it matters, in one line.
```

- One `###` heading per section the PR touches: `Added`, `Changed`, `Breaking`, `Deprecated`, `Removed`, `Fixed`, `Security`, or `Internal / Infra`.
- `- ` bullets under each, in the changelog's usual style.
- Older releases in `CHANGELOG.md` group entries by crate; fragments don't, so name the crate in the bullet when the change isn't in `makegov-tango`.
- Don't edit the changelog itself; the check refuses it. The exception is correcting a bullet already there: edit it on a PR labeled `changelog: correction`.

`mgt changelog preview` shows what the fold will do, and `mgt changelog check` runs the CI check locally.
