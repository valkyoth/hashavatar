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
mkdir -p fuzz/fuzz_targets
cp "$root/fuzz/Cargo.toml" "$root/fuzz/Cargo.lock" fuzz/
for target in "$root"/fuzz/fuzz_targets/*.rs; do
    touch "fuzz/fuzz_targets/${target##*/}"
done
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
    grep -Fq "dependency policy: ${2:-hashavatar-core expected }" result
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
cp "$root/$core" "$core"

for manifest in Cargo.toml fuzz/Cargo.toml; do
    for override in patch.crates-io replace; do
        printf '\n[%s]\n' "$override" >> "$manifest"
        expect_rejection "$manifest override" "source overrides"
        cp "$root/$manifest" "$manifest"
    done
done

mkdir .cargo fuzz/.cargo
for config in .cargo/config .cargo/config.toml fuzz/.cargo/config fuzz/.cargo/config.toml; do
    for override in '[patch.crates-io]' '[source.crates-io]' 'paths = []' 'include = []'; do
        printf '%s\n' "$override" > "$config"
        expect_rejection "$config override" "source overrides"
    done
    rm "$config"
done
printf '[build]\njobs = 2\n' > .cargo/config.toml
"$validate"

# A local dependency in the separate workspace must fail the resolved graph
# check even when there are no override tables.
mkdir -p extra/src
touch extra/src/lib.rs
printf '[package]\nname = "extra"\nversion = "1.0.0"\nedition = "2024"\n[workspace]\n' > extra/Cargo.toml
printf '\n[dependencies.extra]\npath = "../extra"\n' >> fuzz/Cargo.toml
cargo metadata --manifest-path fuzz/Cargo.toml --offline --format-version 1 >/dev/null
expect_rejection "unexpected local dependency" "unexpected resolved source for extra"
echo "dependency policy regression tests: ok"
