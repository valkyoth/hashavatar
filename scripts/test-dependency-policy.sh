#!/usr/bin/env sh
set -eu

root="$(pwd)"
fixture="$(mktemp -d)"
trap 'rm -rf "$fixture"' EXIT
cd "$fixture"
mkdir src
touch src/lib.rs
cp "$root/Cargo.toml" Cargo.toml
"$root/scripts/validate-dependencies.sh" > /dev/null

expect_rejection() {
    if "$root/scripts/validate-dependencies.sh" > result 2>&1; then
        echo "dependency policy test: accepted $1" >&2
        exit 1
    fi
    # A fixture syntax error must not count as a policy rejection.
    grep -q 'dependency policy: direct dependency set changed' result
}

for section in dependencies dev-dependencies build-dependencies; do
    # Target-scoped additions must be checked even on a different host.
    cp "$root/Cargo.toml" Cargo.toml
    printf '\n[target."cfg(windows)".%s]\nunreviewed = "1"\n' "$section" >> Cargo.toml
    expect_rejection "extra $section entry"
done

sed 's/^palette = {/palette_alias = { package = "palette",/' "$root/Cargo.toml" > Cargo.toml
expect_rejection "renamed dependency"
sed '/^roxmltree = /d; /^\[dependencies\]$/a\
roxmltree = "0.21.2"
' "$root/Cargo.toml" > Cargo.toml
expect_rejection "dev dependency moved into the runtime graph"
echo "dependency policy regression tests: ok"
