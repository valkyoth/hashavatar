#!/usr/bin/env sh
set -eu

echo "format features: codec-free builds"
cargo check -p hashavatar-core --no-default-features
cargo check -p hashavatar-formats --no-default-features
cargo check -p hashavatar --no-default-features

core_tree="$(cargo tree -p hashavatar-core -e normal)"
minimal_tree="$(cargo tree -p hashavatar-formats --no-default-features -e normal)"
facade_tree="$(cargo tree -p hashavatar --no-default-features -e normal)"
case "$core_tree$minimal_tree$facade_tree" in
    *" heifer"*|*" image v"*|*" image-webp v"*|*" png v"*|*" gif v"*|*" zune-jpeg v"*)
        echo "format features: codec dependency leaked into a codec-free graph" >&2
        exit 1
        ;;
esac

check_profile() {
    feature="$1"
    required="$2"
    shift 2
    echo "format features: $feature"
    cargo check -p hashavatar-formats --no-default-features --features "$feature"
    cargo check -p hashavatar --no-default-features --features "$feature"
    tree="$(cargo tree -p hashavatar-formats --no-default-features --features "$feature" -e normal)"
    case "$tree" in
        *"$required"*)
            ;;
        *)
            echo "format features: $feature is missing $required" >&2
            exit 1
            ;;
    esac
    for forbidden in "$@"; do
        case "$tree" in
            *"$forbidden"*)
                echo "format features: $feature unexpectedly includes $forbidden" >&2
                exit 1
                ;;
        esac
    done
}

check_profile webp "image-webp v" " png v" " gif v" "zune-jpeg v" " heifer"
check_profile png " png v" "image-webp v" " gif v" "zune-jpeg v" " heifer"
check_profile jpeg "zune-jpeg v" "image-webp v" " png v" " gif v" " heifer"
check_profile gif " gif v" "image-webp v" " png v" "zune-jpeg v" " heifer"

check_profile avif " heifer v" " image v"
cargo test --locked -p hashavatar-formats --no-default-features --features avif

for package in hashavatar hashavatar-formats; do
    defaults="$(cargo tree --locked -p "$package" -e normal)"
    case "$defaults" in
        *" heifer"*) echo "$package: AVIF leaked into defaults" >&2; exit 1 ;;
    esac
    aggregate="$(cargo tree --locked -p "$package" --no-default-features --features all-formats -e normal)"
    case "$aggregate" in
        *" heifer v"*) ;;
        *) echo "$package: all-formats missing AVIF" >&2; exit 1 ;;
    esac
done

echo "format features: all established formats"
cargo check -p hashavatar-formats --all-features
cargo check -p hashavatar --all-features

echo "format features: ok"
