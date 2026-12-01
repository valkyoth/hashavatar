#!/usr/bin/env sh
set -eu

work_dir="$(mktemp -d)"
trap 'rm -rf "$work_dir"' EXIT

cargo metadata --no-deps --format-version 1 > "$work_dir/metadata.json"
jq -er '
    .workspace_root as $root
    | .packages[]
    | select(.manifest_path == ($root + "/Cargo.toml") and .name == "hashavatar")
    | [.dependencies[] | [(.kind // "normal"), .name, (.rename // .name)]]
    | sort[] | @tsv
' "$work_dir/metadata.json" > "$work_dir/actual"

# Compare kind, package name and local crate name, including optional dependencies.
awk '{print $1 "\t" $2 "\t" $2}' > "$work_dir/expected" <<'DEPENDENCIES'
dev roxmltree
dev serde_json
dev sha2
normal blake3
normal image
normal palette
normal rand
normal sanitization
normal sanitization-crypto-interop
normal serde
normal subtle
normal xxhash-rust
DEPENDENCIES

if ! diff -u "$work_dir/expected" "$work_dir/actual"; then
    echo "dependency policy: direct dependency set changed" >&2
    exit 1
fi

echo "dependency policy: ok"
