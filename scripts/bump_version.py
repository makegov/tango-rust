#!/usr/bin/env python3
"""Set the workspace version, and every file that tracks it, in lockstep.

Usage:
  python3 scripts/bump_version.py X.Y.Z
  python3 scripts/bump_version.py --current

Prints the new (or current) version on stdout and each changed file on stderr, and writes nothing unless every file updates cleanly.

The changelog, commit, and tag belong to `.github/workflows/version.yml`.

What moves with the version:
  - `Cargo.toml`: `[workspace.package] version`.
  - Every path dependency on a workspace crate that inherits that version, in the root `[workspace.dependencies]` or a member's own manifest.
  - `Cargo.lock`: those crates' own entries.
  - Markdown install pins such as `makegov-tango = "0.4"`, keeping each pin's precision, and the README's `Pre-1.0 — vX.Y.Z` banner.
"""

from __future__ import annotations

import argparse
import os
import re
import sys
from pathlib import Path

SEMVER = re.compile(r"^(\d+)\.(\d+)\.(\d+)$")
SECTION = re.compile(r"^\s*\[([^\]]+)\]\s*(#.*)?$")
BANNER = re.compile(r"(\*\*Pre-1\.0 — v)\d+\.\d+\.\d+(\.\*\*)")
SKIP_DIRS = {"target", "node_modules", "changelog.d"}


class BumpError(Exception):
    pass


def default_root() -> Path:
    return Path(__file__).resolve().parent.parent


def check_target(current: str, new: str) -> None:
    """Refuse a version that isn't plain `MAJOR.MINOR.PATCH` or doesn't move forward."""
    if not SEMVER.match(new):
        raise BumpError(f"{new!r} isn't MAJOR.MINOR.PATCH")
    if not SEMVER.match(current):
        raise BumpError(f"workspace version {current!r} isn't MAJOR.MINOR.PATCH")
    if tuple(map(int, new.split("."))) <= tuple(map(int, current.split("."))):
        raise BumpError(f"{new} isn't newer than the workspace version {current}")


def requirement(version: str, precision: int) -> str:
    """`version` cut to the number of components an existing requirement used: `0.5` for a `0.4` pin, `0.5.0` for `0.4.0`."""
    return ".".join(version.split(".")[: max(1, min(precision, 3))])


def section_spans(text: str) -> list[tuple[str, int, int]]:
    """(header, start, end) character spans of each TOML `[section]`, the body running to the next header."""
    lines = text.splitlines(keepends=True)
    offsets, pos = [], 0
    for line in lines:
        offsets.append(pos)
        pos += len(line)
    headers = [(i, m.group(1).strip()) for i, line in enumerate(lines) if (m := SECTION.match(line))]
    spans = []
    for n, (i, name) in enumerate(headers):
        end = offsets[headers[n + 1][0]] if n + 1 < len(headers) else len(text)
        spans.append((name, offsets[i], end))
    return spans


def section_body(text: str, name: str) -> tuple[int, int] | None:
    return next(((start, end) for header, start, end in section_spans(text) if header == name), None)


def workspace_version(manifest: str) -> tuple[str, int, int]:
    """The `[workspace.package]` version and its character span in the manifest."""
    span = section_body(manifest, "workspace.package")
    if span is None:
        raise BumpError("Cargo.toml has no [workspace.package] section")
    m = re.compile(r'^version\s*=\s*"([^"]+)"', re.M).search(manifest, span[0], span[1])
    if m is None:
        raise BumpError("[workspace.package] in Cargo.toml has no version")
    return m.group(1), m.start(1), m.end(1)


def member_manifests(root: Path, manifest: str) -> list[Path]:
    span = section_body(manifest, "workspace")
    if span is None:
        raise BumpError("Cargo.toml has no [workspace] section")
    m = re.compile(r"^members\s*=\s*\[(.*?)\]", re.M | re.S).search(manifest, span[0], span[1])
    if m is None:
        return []
    paths: list[Path] = []
    for pattern in re.findall(r'"([^"]+)"', m.group(1)):
        for member in sorted(root.glob(pattern)):
            if (member / "Cargo.toml").is_file():
                paths.append(member / "Cargo.toml")
    return paths


def lockstep_crates(member_paths: list[Path]) -> set[str]:
    """Names of the members whose version is inherited from `[workspace.package]`; a member with its own version (`xtask`) stays put."""
    names = set()
    for path in member_paths:
        text = path.read_text()
        span = section_body(text, "package")
        if span is None:
            continue
        body = text[span[0] : span[1]]
        name = re.search(r'^name\s*=\s*"([^"]+)"', body, re.M)
        inherits = re.search(r"^version\.workspace\s*=\s*true\b|^version\s*=\s*\{\s*workspace\s*=\s*true\s*\}", body, re.M)
        if name and inherits:
            names.add(name.group(1))
    return names


def bump_path_dependencies(manifest: str, crates: set[str], new: str) -> str:
    """Rewrite `version = "..."` on each inline-table path dependency that names a lockstep crate (by key, or by `package =`)."""
    dep = re.compile(r'^([ \t]*)([A-Za-z0-9_-]+)(\s*=\s*\{)([^}\n]*)(\})', re.M)
    version = re.compile(r'(\bversion\s*=\s*")([^"]+)(")')

    def rewrite(m: re.Match[str]) -> str:
        body = m.group(4)
        renamed = re.search(r'\bpackage\s*=\s*"([^"]+)"', body)
        target = renamed.group(1) if renamed else m.group(2)
        if target not in crates or not re.search(r"\bpath\s*=", body):
            return m.group(0)
        body = version.sub(lambda v: v.group(1) + requirement(new, v.group(2).count(".") + 1) + v.group(3), body)
        return m.group(1) + m.group(2) + m.group(3) + body + m.group(5)

    return dep.sub(rewrite, manifest)


def bump_lockfile(lock: str, crates: set[str], old: str, new: str) -> str:
    """Move the lockfile's own entries for the lockstep crates; registry packages carry a `source` and are never touched."""
    blocks = re.split(r"(?m)^(?=\[\[package\]\]$)", lock)
    out = []
    for block in blocks:
        name = re.search(r'(?m)^name = "([^"]+)"$', block)
        if name and name.group(1) in crates and not re.search(r"(?m)^source = ", block):
            block = re.sub(r'(?m)^version = "[^"]+"$', f'version = "{new}"', block, count=1)
        for crate in crates:
            block = block.replace(f'"{crate} {old}"', f'"{crate} {new}"')
        out.append(block)
    return "".join(out)


def pin_pattern(crates: set[str]) -> re.Pattern[str]:
    names = "|".join(re.escape(c) for c in sorted(crates, key=len, reverse=True))
    return re.compile(rf'(?<![\w-])({names})(?![\w-])(\s*=\s*)(?:"(\d+(?:\.\d+){{0,2}})"|(\{{[^}}\n]*\}}))')


def find_pins(text: str, crates: set[str]) -> list[tuple[str, str]]:
    """(crate, requirement) for each install pin in a markdown file: `name = "0.4"` or `name = { version = "0.4", ... }` without a `path`."""
    pins = []
    for m in pin_pattern(crates).finditer(text):
        if m.group(3) is not None:
            pins.append((m.group(1), m.group(3)))
            continue
        table = m.group(4)
        req = re.search(r'\bversion\s*=\s*"([^"]+)"', table)
        if req and not re.search(r"\bpath\s*=", table):
            pins.append((m.group(1), req.group(1)))
    return pins


def bump_pins(text: str, crates: set[str], new: str) -> str:
    def rewrite(m: re.Match[str]) -> str:
        if m.group(3) is not None:
            return f'{m.group(1)}{m.group(2)}"{requirement(new, m.group(3).count(".") + 1)}"'
        table = m.group(4)
        if re.search(r"\bpath\s*=", table):
            return m.group(0)
        table = re.sub(r'(\bversion\s*=\s*")([^"]+)(")', lambda v: v.group(1) + requirement(new, v.group(2).count(".") + 1) + v.group(3), table)
        return m.group(1) + m.group(2) + table

    return BANNER.sub(lambda b: b.group(1) + new + b.group(2), pin_pattern(crates).sub(rewrite, text))


def markdown_files(root: Path) -> list[Path]:
    """Every markdown file a reader could copy a pin from; dot-directories, build output, fragments, and the changelog are left out."""
    found = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = sorted(d for d in dirnames if not d.startswith(".") and d not in SKIP_DIRS)
        for name in sorted(filenames):
            path = Path(dirpath) / name
            if name.endswith(".md") and path != root / "CHANGELOG.md":
                found.append(path)
    return found


def plan(root: Path, new: str) -> tuple[str, dict[Path, str]]:
    """(old version, {path: new text}) for every file the bump changes, computed before anything is written."""
    manifest_path = root / "Cargo.toml"
    manifest = manifest_path.read_text()
    old, start, end = workspace_version(manifest)
    check_target(old, new)
    members = member_manifests(root, manifest)
    crates = lockstep_crates(members)
    if not crates:
        raise BumpError("no workspace member inherits [workspace.package] version")

    writes: dict[Path, str] = {manifest_path: bump_path_dependencies(manifest[:start] + new + manifest[end:], crates, new)}
    for path in members:
        writes[path] = bump_path_dependencies(path.read_text(), crates, new)
    lock_path = root / "Cargo.lock"
    if lock_path.is_file():
        writes[lock_path] = bump_lockfile(lock_path.read_text(), crates, old, new)
    for path in markdown_files(root):
        writes[path] = bump_pins(path.read_text(), crates, new)

    changed = {path: text for path, text in writes.items() if text != path.read_text()}
    return old, changed


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("version", nargs="?", help="the new version, X.Y.Z")
    parser.add_argument("--current", action="store_true", help="print the workspace version and exit")
    parser.add_argument("--root", type=Path, default=default_root(), help=argparse.SUPPRESS)
    args = parser.parse_args(argv)
    root = args.root.resolve()

    try:
        if args.current:
            print(workspace_version((root / "Cargo.toml").read_text())[0])
            return 0
        if args.version is None:
            parser.error("a version (X.Y.Z) or --current is required")
        new = args.version
        old, changed = plan(root, new)
    except BumpError as e:
        print(f"bump_version: {e}", file=sys.stderr)
        return 1

    for path, text in changed.items():
        path.write_text(text)
        print(f"updated {path.relative_to(root)}", file=sys.stderr)
    print(f"{old} -> {new}", file=sys.stderr)
    print(new)
    return 0


if __name__ == "__main__":
    sys.exit(main())
