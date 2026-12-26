#!/usr/bin/env sh
set -eu

python3 "$(dirname "$0")/validate_dependencies.py"

if cargo tree -p hashavatar-core -e normal | grep -q '^.*image v'; then
    echo "dependency policy: image leaked into hashavatar-core" >&2
    exit 1
fi

if cargo tree -p hashavatar --no-default-features -e normal | grep -q '^.*image v'; then
    echo "dependency policy: image leaked into the codec-free facade" >&2
    exit 1
fi

echo "dependency policy: ok"
