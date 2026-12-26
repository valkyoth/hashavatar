#!/usr/bin/env python3
"""Check all six public surfaces, independent feature profiles and SemVer."""
import argparse
import difflib
import itertools
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
SNAPSHOTS = ROOT / "docs" / "api"
NIGHTLY = "nightly-2026-12-25"


def output(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True)


def snapshots(packages, update):
    if output("cargo", "public-api", "--version").strip() != "cargo-public-api 0.53.0":
        raise SystemExit("Install cargo-public-api 0.53.0")
    for package in packages:
        name = package["name"]
        surface = output("cargo", "+" + NIGHTLY, "public-api", "-ss", "--color", "never",
                         "--all-features", "-p", name, "--target", "x86_64-unknown-linux-gnu")
        # Host-specific aliases are also exercised by the Apple target CI check.
        features = json.dumps(package["features"], sort_keys=True, indent=2)
        current = features + "\n\n" + surface
        path = SNAPSHOTS / (name + ".txt")
        if update:
            SNAPSHOTS.mkdir(exist_ok=True)
            path.write_text(current, encoding="utf-8")
        elif current != (expected := path.read_text(encoding="utf-8")):
            print("".join(difflib.unified_diff(expected.splitlines(True), current.splitlines(True))))
            raise SystemExit(f"Unexpected public API or feature change: {name}")
        print(f"API: {name} OK")


def profiles(packages):
    count = 0
    for package in packages:
        name = package["name"]
        # Expand aliases (including defaults) to avoid testing the same graph twice.
        features = sorted(set(package["features"]) - {"default", "all-formats"})
        for n in range(len(features) + 1):
            for subset in itertools.combinations(features, n):
                if name == "hashavatar-gpu" and subset == ("metal",):
                    # Metal is tested on its actual compile target, not a Linux stub.
                    target = ["--target", "aarch64-apple-darwin"]
                else:
                    target = []
                subprocess.run(["cargo", "check", "--quiet", "--locked", "--lib", "-p", name,
                                "--no-default-features", "--features", ",".join(subset),
                                *target], cwd=ROOT, check=True)
                count += 1
    print(f"Feature profiles: {count} passed")


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--update", action="store_true", help="regenerate reviewed snapshots")
    cli.add_argument("--profiles", action="store_true")
    cli.add_argument("--baseline", help="compare against a local Git revision")
    args = cli.parse_args()
    packages = json.loads(output("cargo", "metadata", "--locked", "--no-deps",
                                 "--format-version", "1"))["packages"]
    snapshots(packages, args.update)
    if args.profiles:
        profiles(packages)
    if args.baseline:
        if output("cargo", "semver-checks", "--version").strip() != "cargo-semver-checks 0.49.0":
            raise SystemExit("Install cargo-semver-checks 0.49.0")
        subprocess.run(["cargo", "+1.98.1", "semver-checks", "--workspace", "--baseline-rev",
                        args.baseline, "--release-type", "patch", "--all-features"], cwd=ROOT, check=True)
