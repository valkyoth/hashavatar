#!/usr/bin/env sh
set -eu

root="$(pwd)"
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
echo "dependency policy regression tests: ok"
