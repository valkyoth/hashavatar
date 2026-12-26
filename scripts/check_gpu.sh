#!/usr/bin/env sh
set -eu

# Inspect each consumer independently; --workspace would unify core features.
for package in hashavatar hashavatar-formats hashavatar-schema hashavatar-heapless; do
    graph="$(cargo tree --locked -p "$package" --all-features -e normal,features)"
    case "$graph" in
        *" hashavatar-gpu v"*|*'hashavatar-core feature "backend-v1"'*|*" wgpu v"*)
            echo "gpu: unexpected backend in $package" >&2
            exit 1
            ;;
    esac
done
graph="$(cargo tree --locked -p hashavatar-gpu -e normal,features)"
case "$graph" in
    *'hashavatar-core feature "backend-v1"'*) ;;
    *) echo "gpu: missing V1 protocol" >&2; exit 1 ;;
esac
case "$graph" in
    *'hashavatar-core feature "alloc"'*|*" hashavatar v"*|*" image v"*|*" wgpu v"*|*" serde v"*)
        echo "gpu: unexpected dependency in standalone preflight" >&2
        exit 1
        ;;
esac

cargo test --locked -p hashavatar-core --no-default-features --features backend-v1 backend::v1
cargo test --locked -p hashavatar-gpu
echo "gpu: isolated preflight ok"
