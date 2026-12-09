"""Pin the shared `observed-types.json` into `inputs/`, types only: every path's `examples` (sampled prod values) is dropped.

Run it through `cargo xtask pin-observed <path>`, then `cargo xtask models` to regenerate from the new pin.
"""

import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: pin.py <observed-types.json>")
    with open(sys.argv[1], encoding="utf-8") as f:
        data = json.load(f)
    for paths in data["resources"].values():
        for info in paths.values():
            info.pop("examples", None)
    out = os.path.join(HERE, "inputs", "observed-types.json")
    with open(out, "w", encoding="utf-8", newline="\n") as f:
        f.write(json.dumps(data, indent=1) + "\n")
    print(os.path.relpath(out, os.path.dirname(os.path.dirname(HERE))))


if __name__ == "__main__":
    main()
