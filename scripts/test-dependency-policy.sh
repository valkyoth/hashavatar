#!/usr/bin/env sh
set -eu

root="$(pwd)"
python3 -c '
import sys, tomllib
for path in ("deny.toml", "fuzz/deny.toml"):
    with open(path, "rb") as file:
        policy = tomllib.load(file)
    if policy["sources"] != {
        "unknown-registry": "deny", "unknown-git": "deny",
        "allow-registry": ["https://github.com/rust-lang/crates.io-index"], "allow-git": [],
    } or policy["advisories"] != {
        "version": 2, "ignore": [], "yanked": "deny", "unmaintained": "all", "unsound": "all",
    }:
        sys.exit(f"dependency policy: review source or advisory changes in {path}")
'
fixture="$(mktemp -d)"
trap 'rm -rf "$fixture"' EXIT
cd "$fixture"
for package in . crates/hashavatar-core crates/hashavatar-formats crates/hashavatar-heapless crates/hashavatar-schema crates/hashavatar-gpu; do
    mkdir -p "$package/src"
    cp "$root/$package/Cargo.toml" "$package/Cargo.toml"
    touch "$package/src/lib.rs"
done
mkdir crates/hashavatar-gpu/examples
touch crates/hashavatar-gpu/examples/render.rs
mkdir crates/hashavatar-schema/examples
touch crates/hashavatar-schema/examples/service.rs
cp "$root/Cargo.lock" .
mkdir examples
touch examples/encoded_webp.rs

validate="$root/scripts/validate-dependencies.sh"
"$validate"
core=crates/hashavatar-core/Cargo.toml
expect_rejection() {
    if "$validate" > result 2>&1; then
        echo "dependency policy test: accepted $1" >&2
        exit 1
    fi
    grep -q '^dependency policy: hashavatar-core expected ' result
}

for section in dependencies dev-dependencies build-dependencies; do
    cp "$root/$core" "$core"
    printf '\n[target."cfg(windows)".%s]\nunreviewed = "1"\n' "$section" >> "$core"
    expect_rejection "extra $section entry"
done
sed -e 's|sanitization/alloc|sanitizer/alloc|' -e 's/^sanitization.workspace = true/sanitizer = { package = "sanitization", version = "2" }/' "$root/$core" > "$core"
expect_rejection "renamed dependency"
sed 's/^\[dev-dependencies\]$/[build-dependencies]/' "$root/$core" > "$core"
expect_rejection "changed dependency kind"
sed 's|^sanitization.workspace = true|sanitization = { git = "https://example.invalid/sanitization" }|' "$root/$core" > "$core"
expect_rejection "git source for an admitted dependency"
echo "dependency policy regression tests: ok"
