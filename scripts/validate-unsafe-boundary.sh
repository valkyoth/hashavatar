#!/usr/bin/env sh
set -eu

for lib in src/lib.rs crates/*/src/lib.rs; do
    if ! grep -Fxq '#![forbid(unsafe_code)]' "$lib"; then
        echo "unsafe boundary: $lib must keep #![forbid(unsafe_code)]" >&2
        exit 1
    fi
done

if grep -RIn --include '*.rs' \
    -e 'unsafe[[:space:]]' \
    -e '#\[allow(unsafe_code)\]' \
    -e '#!\[allow(unsafe_code)\]' \
    src crates
then
    echo "unsafe boundary: unsafe code or unsafe-code allowance found in src/" >&2
    exit 1
fi

echo "unsafe boundary: ok"
