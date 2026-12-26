# Hashavatar 2.0.0 verification

Use Rust 1.101.0 for development and release. Rust 1.90.0 is the minimum.
The commands below are run from a Linux workspace checkout. See the
[release procedure](RELEASE.md) for promotion and final evidence.

## Repeatable checks

```sh
cargo fetch --locked
scripts/stable_release_gate.sh check
scripts/check_kani.sh --required
cargo test --locked --workspace --release --all-features -- --include-ignored
```

The check gate covers normal tests, lints, policy checks, docs, packaged
consumers, compilation of the fuzz harnesses, reproducibility and local
assurance tools. Compiling a harness is not a fuzz campaign. Release mode
requires [Kani](KANI.md) and SBOM tooling, and adds API compatibility checks.
The extended tests cover the [catalog](CATALOG_CONTRACT.md#verification),
ordered layers, all codecs, maximum AVIF dimensions and GPU comparisons.
Record which adapters actually ran: installation of a driver is not evidence
of hardware coverage.

## Public contracts

```sh
rustup toolchain install nightly-2026-12-25 1.98.1 --profile minimal
rustup target add aarch64-apple-darwin
cargo install --locked cargo-public-api --version 0.53.0
cargo install --locked cargo-semver-checks --version 0.49.0
python3 scripts/check_api.py --profiles --baseline ef490925c1eab67b51f539f33ec401d0fed9bcf3
python3 scripts/check_consumers.py
```

The comparison needs the baseline commit in local history. Rust 1.98.1
is only for the SemVer checker, whose pinned reader does not support the
development compiler's rustdoc JSON. The six [snapshots](api/) include
feature declarations and simplified all-feature Linux APIs, excluding
auto-trait and blanket implementations. Review any diff before regenerating
with `--update`. The 89 distinct feature profiles include a Metal target
compile check. They are not 89 runtime configurations.

The consumer check extracts all six Cargo archives, compares their READMEs,
builds minimal and combined applications and checks expected compiler
diagnostics for private interfaces, disabled features and storage reuse.
It runs without registry publication. Repeat after changing version metadata.

## Portability

Install Wasmtime, QEMU user-mode tools and the three Rust targets below.
Run the same frozen catalog and artwork fixtures with each runner:

```sh
rustup target add wasm32-wasip1 aarch64-unknown-linux-musl i686-unknown-linux-musl
env \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUNNER=qemu-aarch64 \
    CARGO_TARGET_I686_UNKNOWN_LINUX_MUSL_LINKER=rust-lld \
    CARGO_TARGET_I686_UNKNOWN_LINUX_MUSL_RUNNER=qemu-i386 \
    CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime \
    cargo test --locked --release --no-default-features \
    --target wasm32-wasip1 \
    --target aarch64-unknown-linux-musl \
    --target i686-unknown-linux-musl \
    --test catalog_matrix --test catalog_port -- \
    approved_automatic_and_stacked_artwork complete_catalog_has_a_stable_aggregate_pixel_fingerprint
```

The fixtures passed on these three targets and Linux with thin LTO.
Focused Miri checks cover invalid dimensions and mismatched output surfaces,
not native driver code. Windows coverage is compile-only. The Linux Vulkan
comparison ran on Radeon and llvmpipe; physical Metal evidence is from
the M2 Pro run at `ef49092`, not a new Apple hardware run. See the
[GPU contract](GPU_CONTRACT.md) for the comparison limits.

## Indicative measurements

The [consumer](../scripts/fixtures/consumer.rs) uses the default style,
seed 7 and public identifier `public-user`. These are single Linux release
samples, not throughput guarantees. The CPU column renders a prepared avatar;
the caller-storage column includes preparing the request. The last two
columns count logical bytes, not process RSS or peak memory.

| Square side | CPU | Caller storage | RGBA bytes | GPU buffer bytes |
| ---: | ---: | ---: | ---: | ---: |
| 64 | 49 us | 49 us | 16,384 | 36,296 |
| 256 | 616 us | 613 us | 262,144 | 527,816 |
| 1024 | 9.21 ms | 8.99 ms | 4,194,304 | 8,392,136 |
| 2048 | 35.71 ms | 35.74 ms | 16,777,216 | 33,557,960 |

Compare repeated runs on the same host and compiler. Investigate sustained
median regressions above 20%; do not fail CI on a single wall-clock sample.
Budget [workspace storage](HEAPLESS_CONTRACT.md), [AVIF buffering](AVIF_ADMISSION.md),
driver memory and simultaneous requests separately.
