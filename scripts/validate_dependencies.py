"""Validate declared and resolved dependencies from the repository root."""
import json
from pathlib import Path
import subprocess
import sys
import tomllib

REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"
ROOT = Path.cwd()


def reject_overrides(path, keys):
    with path.open("rb") as stream:
        blocked = keys.intersection(tomllib.load(stream))
    if blocked:
        sys.exit(f"dependency policy: source overrides in {path}: {sorted(blocked)}")


def metadata(*args):
    return json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1", *args]
    ))


# Check both Cargo config spellings before invoking Cargo. Do not follow
# included configurations whose contents are outside the repository policy.
for directory in (Path("."), Path("fuzz")):
    reject_overrides(directory / "Cargo.toml", {"patch", "replace"})
    for filename in ("config", "config.toml"):
        config = directory / ".cargo" / filename
        if config.exists():
            reject_overrides(config, {"patch", "replace", "source", "paths", "include"})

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
packages = {p["name"]: p for p in metadata("--no-deps")["packages"]}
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
        elif dep["source"] != REGISTRY:
            sys.exit(f"dependency policy: {name} expected crates.io source for {target}")

# A patch can retain the original registry declaration while changing the
# resolved package. Only the known local manifests may have no source ID.
local = {name: ROOT / "crates" / name / "Cargo.toml" for name in expected}
local["hashavatar"] = ROOT / "Cargo.toml"
for manifest in ("Cargo.toml", "fuzz/Cargo.toml"):
    if manifest == "fuzz/Cargo.toml":
        local["hashavatar-fuzz"] = ROOT / manifest
    graph = metadata("--all-features", "--manifest-path", manifest)
    for package in graph["packages"]:
        name = package["name"]
        if name in local:
            if package["source"] is None and Path(package["manifest_path"]) == local[name]:
                continue
        elif package["source"] == REGISTRY:
            continue
        sys.exit(f"dependency policy: unexpected resolved source for {name} in {manifest}")
