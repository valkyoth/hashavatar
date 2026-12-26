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

# Check both provider graphs even on a host that can execute only one.
check_driver() {
    driver="$(cargo tree --locked -p hashavatar-gpu --target "$1" --features "$2" -e normal -f '{p} [{f}]')"
    case "$driver" in
        *" hashavatar-formats v"*|*" image v"*|*"$4"*)
            echo "gpu: unexpected driver or codec in $2" >&2
            exit 1
            ;;
        *" wgpu v"*"[$3]"*) ;;
        *) echo "gpu: unexpected wgpu features for $2" >&2; exit 1 ;;
    esac
}
check_driver aarch64-apple-darwin metal metal,std,wgsl " ash v"
check_driver x86_64-unknown-linux-gnu vulkan std,vulkan,wgsl " objc2-metal v"
check_driver x86_64-pc-windows-msvc vulkan std,vulkan,wgsl " objc2-metal v"

case "$(rustc -vV)" in
    *-linux-*|*-windows-*) backend=vulkan ;;
    *-apple-darwin*) backend=metal ;;
    *) exit 0 ;;
esac
cargo test --locked -p hashavatar-gpu --features "$backend" --release
