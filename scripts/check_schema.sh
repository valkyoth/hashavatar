#!/usr/bin/env sh
set -eu

for package in hashavatar hashavatar-core hashavatar-heapless hashavatar-formats; do
    graph="$(cargo tree --locked -p "$package" --all-features -e normal)"
    case "$graph" in
        *" hashavatar-schema v"*|*" serde v"*|*" serde_core v"*|*" serde_json v"*)
            echo "schema: serialization dependency leaked into $package" >&2
            exit 1
            ;;
    esac
done

for features in "" json-schema serde serde,json-schema; do
    graph="$(cargo tree --locked -p hashavatar-schema --no-default-features --features "$features" -e normal)"
    case "$graph" in
        *" image v"*|*" hashavatar-formats v"*)
            echo "schema: unexpected codec dependency" >&2
            exit 1
            ;;
    esac
    case "$features" in
        *serde*) ;;
        *)
            case "$graph" in
                *" serde v"*|*" serde_core v"*|*" serde_json v"*)
                    echo "schema: unexpected serialization dependency" >&2
                    exit 1
                    ;;
            esac
            ;;
    esac
    cargo test --locked -p hashavatar-schema --no-default-features --features "$features"
done
output="$(cargo run --quiet --locked -p hashavatar-schema --features serde --example service 2>&1)"
if [ -n "$output" ]; then
    echo "schema: the service example must not log request data or asset keys" >&2
    exit 1
fi
