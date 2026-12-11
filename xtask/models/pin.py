"""Pin the shared `observed-types.pinned.json` into `inputs/observed-types.json`, byte for byte.

The four SDKs pin the same bytes, so this copies the file as it is; it refuses one that still carries sampled values (`examples`), since the pinned file holds types only.
Run it through `cargo xtask pin-observed <path>`, then `cargo xtask models` to regenerate from the new pin.
"""

import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: pin.py <observed-types.pinned.json>")
    with open(sys.argv[1], "rb") as f:
        raw = f.read()
    data = json.loads(raw)
    sampled = [f"{r}:{p}" for r, paths in data["resources"].items() for p, info in paths.items() if "examples" in info]
    if sampled:
        sys.exit(f"{sys.argv[1]} carries sampled values (`examples` at {sampled[0]} and {len(sampled) - 1} more); pin the types-only file")
    out = os.path.join(HERE, "inputs", "observed-types.json")
    with open(out, "wb") as f:
        f.write(raw)
    print(os.path.relpath(out, os.path.dirname(os.path.dirname(HERE))))


if __name__ == "__main__":
    main()
