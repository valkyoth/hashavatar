#!/usr/bin/env sh
set -eu

mode="${1:-check}"

case "$mode" in
    check | release)
        ;;
    *)
        echo "usage: scripts/stable_release_gate.sh [check|release]" >&2
        exit 2
        ;;
esac

cargo_version="$(python3 -c '
import json, subprocess
data = json.loads(subprocess.check_output(["cargo", "metadata", "--no-deps", "--format-version", "1"]))
print(next(package["version"] for package in data["packages"] if package["name"] == "hashavatar"))
')"

if [ "$mode" = "release" ]; then
    case "$cargo_version" in
        *-*)
            echo "stable release gate: release mode requires a stable Cargo.toml version, got $cargo_version" >&2
            exit 1
            ;;
    esac
fi

echo "stable release gate: standard checks"
scripts/checks.sh

echo "stable release gate: packaged consumers"
python3 scripts/check_consumers.py
if [ "$mode" = "release" ]; then
    echo "stable release gate: public API and compatibility"
    python3 scripts/check_api.py --profiles --baseline ef490925c1eab67b51f539f33ec401d0fed9bcf3
fi

echo "stable release gate: docs"
cargo doc --workspace --no-deps

echo "stable release gate: fuzz harnesses"
scripts/check_fuzz.sh

echo "stable release gate: Kani proofs"
if [ "$mode" = "release" ]; then
    scripts/check_kani.sh --required
else
    scripts/check_kani.sh
fi

echo "stable release gate: reproducible .crate package archive"
scripts/reproducible_build_check.sh

echo "stable release gate: SBOM"
if [ "$mode" = "release" ]; then
    scripts/generate-sbom.sh --required
else
    scripts/generate-sbom.sh
fi

echo "stable release gate: package evidence"
cargo package -p hashavatar-core --locked --allow-dirty --list >/dev/null
cargo package -p hashavatar --locked --allow-dirty --list >/dev/null

echo "stable release gate: ok ($mode)"
