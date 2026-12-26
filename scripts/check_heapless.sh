#!/usr/bin/env sh
set -eu

case "${1:-}" in
    "")
        graph="$(cargo tree --locked -p hashavatar-heapless --no-default-features -e normal,features)"
        if printf '%s\n' "$graph" | grep -E 'feature "(alloc|std)"|image v'; then
            echo "heapless: unexpected allocating or codec dependency" >&2
            exit 1
        fi
        cargo check --locked -p hashavatar-core
        cargo test --locked -p hashavatar-core --no-default-features
        cargo test --locked -p hashavatar-heapless --no-default-features
        exit 0
        ;;
    thumbv7em-none-eabihf|wasm32-unknown-unknown) target="$1" ;;
    *) echo "usage: scripts/check_heapless.sh [thumbv7em-none-eabihf|wasm32-unknown-unknown]" >&2; exit 2 ;;
esac

build="$(mktemp -d)"
trap 'rm -rf "$build"' EXIT
cargo build --locked --target-dir "$build" --release --target "$target" \
    -p hashavatar-heapless --no-default-features
lib="$build/$target/release"
set -- -L "dependency=$lib/deps"
for dir in "$lib"/build/*/*/out; do
    if [ -d "$dir" ]; then
        set -- "$@" -L "dependency=$dir"
    fi
done
if [ "$target" = thumbv7em-none-eabihf ]; then
    set -- "$@" -C link-arg=--entry=0
fi
# Retain the renderer even without a platform entry point.
rustc --edition 2024 --target "$target" -C panic=abort -C opt-level=s \
    -C link-dead-code --extern "hashavatar_heapless=$lib/libhashavatar_heapless.rlib" \
    "$@" scripts/fixtures/heapless.rs -o "$build/probe"
test "$(wc -c < "$build/probe")" -gt 10000
echo "heapless: linked without a global allocator for $target"
