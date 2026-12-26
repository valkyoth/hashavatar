#!/usr/bin/env sh
set -eu

work_root="$(mktemp -d)"
trap 'rm -rf "$work_root"' EXIT

first_target="$work_root/reproducible-a"
second_target="$work_root/reproducible-b"

if command -v git >/dev/null 2>&1 && git rev-parse --git-dir >/dev/null 2>&1; then
    SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-$(git log -1 --format=%ct)}"
else
    SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-0}"
fi
export SOURCE_DATE_EPOCH

# Packaging the workspace together lets Cargo use a temporary local registry
# for unpublished companion crates. No package is uploaded.
for target in "$first_target" "$second_target"; do
    CARGO_TARGET_DIR="$target" cargo package --workspace --locked --allow-dirty --no-verify
done

archives="$(cargo metadata --locked --no-deps --format-version 1 | python3 -c '
import json, sys
for package in json.load(sys.stdin)["packages"]:
    print("{name}-{version}.crate".format(**package))
')"
test -n "$archives"
for archive in $archives; do
    first_crate="$first_target/package/$archive"
    second_crate="$second_target/package/$archive"
    test -s "$first_crate"
    test -s "$second_crate"
    cmp "$first_crate" "$second_crate"
    sha256sum "$first_crate" "$second_crate"
done

echo "reproducible package check: all workspace archives are byte-identical"
