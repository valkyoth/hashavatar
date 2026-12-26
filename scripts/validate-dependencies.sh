#!/usr/bin/env sh
set -eu

metadata="$(cargo metadata --locked --no-deps --format-version 1)"
printf '%s' "$metadata" | python3 -c '
import json, sys
from pathlib import Path

# Each entry includes the kind, package name and local dependency name.
expected = {
    "hashavatar": {
        "normal": ["hashavatar-core", "hashavatar-formats"],
        "dev": ["hashavatar-heapless", "roxmltree", "sanitization-crypto-interop"],
    },
    "hashavatar-core": {
        "normal": ["sanitization", "sanitization-crypto-interop", "sha2"],
        "dev": ["roxmltree", "stats_alloc"],
    },
    "hashavatar-heapless": {
        "normal": ["hashavatar-core"],
        "dev": ["stats_alloc"],
    },
    "hashavatar-gpu": {"normal": ["hashavatar-core", "pollster", "sanitization", "wgpu"]},
    "hashavatar-schema": {
        "normal": ["hashavatar-core", "sanitization", "serde", "serde_json"],
    },
    "hashavatar-formats": {
        "normal": ["hashavatar-core", "heifer", "image", "sanitization", "sanitization-crypto-interop"],
    },
}
packages = {p["name"]: p for p in json.load(sys.stdin)["packages"]}
if packages.keys() != expected.keys():
    sys.exit(f"dependency policy: unexpected workspace membership: {sorted(packages)}")
for name, kinds in expected.items():
    admitted = sorted((kind, dep, dep) for kind, deps in kinds.items() for dep in deps)
    actual = sorted((d["kind"] or "normal", d["name"], d["rename"] or d["name"])
                    for d in packages[name]["dependencies"])
    if actual != admitted:
        sys.exit(f"dependency policy: {name} expected {admitted}, got {actual}")
    for dep in packages[name]["dependencies"]:
        target = dep["name"]
        if target in packages:
            path = Path(packages[target]["manifest_path"]).parent
            if dep.get("path") != str(path) or dep["source"] is not None:
                sys.exit(f"dependency policy: {name} expected workspace path for {target}")
        elif dep["source"] != "registry+https://github.com/rust-lang/crates.io-index":
            sys.exit(f"dependency policy: {name} expected crates.io source for {target}")
'

if cargo tree -p hashavatar-core -e normal | grep -q '^.*image v'; then
    echo "dependency policy: image leaked into hashavatar-core" >&2
    exit 1
fi

if cargo tree -p hashavatar --no-default-features -e normal | grep -q '^.*image v'; then
    echo "dependency policy: image leaked into the codec-free facade" >&2
    exit 1
fi

echo "dependency policy: ok"
