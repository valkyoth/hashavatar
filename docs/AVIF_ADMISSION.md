# AVIF Admission

This is a source-only checkpoint, not a stable bitstream guarantee. See the
[format contract](FORMAT_CONTRACT.md) for keys and the shared output API.

## Decision

Use `heifer = "=1.10.0"` with defaults off and only `avif-encoder` requested.
The public RGBA8 entry point handles color conversion, AV1 encoding and the
container. Hashavatar does not implement a codec or parse uploaded files.
The locked normal graph adds seven packages, all declaring Rust 1.88 and
`MIT OR Apache-2.0`: Heifer, its AV1 and HEVC encoder/decoder pairs and
`heifer-isobmff` at 1.10.0, plus `heifer-core` 1.0.0. The HEVC packages
are a cost of the upstream feature graph, not another output capability.
No Heifer dependency enters core or either default codec graph.

The registry lists 1.10.0 on 2026-12-24. This is a recent, changing provider.
Review the complete locked graph on upgrades, including companion versions.
The reviewed graph uses Rust, no native codec or assembly build, no Rayon,
and no unsafe blocks found in the seven packages' Rust sources. Upstream
supports threads; the fixed options request one thread per encode. These
observations are not an audit of every dependency implementation. Check the
lockfiles, both generated SBOMs and dependency policy on each refresh.

A Rust 1.90 prototype of ravif 0.13.0 with defaults disabled still pulled
in Rayon and failed the repository's existing license and duplicate-version
checks, including a fuzz-only dependency. No policy exception was added.

## Pixel and writer contract

- Catalog ID 4, `image/avif`, extension `avif`, provider `heifer/1.10.0`,
  contract `hashavatar/avif-lossless-gbr8-fast/v1`.
- One AV1 image, lossless 8-bit full-range identity GBR (4:4:4), sRGB,
  fast preset, no lossy quality setting. Non-opaque images get a lossless
  monochrome auxiliary alpha plane. Tolerance: zero for every RGBA byte.
- Owned output reuses a full codec vector or copies the file into a compact
  allocation when the codec returned excess capacity. Writer
  output holds the entire file before writing. Hashavatar sanitizes the
  temporary encoded vector on drop, including writer error and unwinding.
  The caller owns successful output, reusable scratch and any written prefix.
  Codec-owned planes, intermediate bitstreams and allocator copies are not
  under Hashavatar's cleanup control. No cleanup is promised on abort.
- `FormatResourceBudget::for_avatar` reports canonical storage, no separate
  Hashavatar color-conversion scratch, and whole-file buffering. It is not
  a peak bound. There is no mid-encode cancellation. Admit work before
  compression, cap concurrent jobs and reserve codec and output headroom.
  A disconnected writer can fail only after compression has completed.

## Local measurements

Linux x86-64, Rust 1.101.0, release consumer with a local path dependency.
Single observations, not service limits or worst cases. Each row is a
fresh process, square automatic Dragon, transparent background, circle
frame, seed 7, identity `avif`. Time surrounds owned `encode` after
preparation; peak RSS and user CPU are process values from GNU time.

| Side | AVIF bytes | Encode ms | Peak KiB | WebP bytes | Encode ms | Peak KiB |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64 | 7,057 | 2.02 | 4,928 | 1,018 | 0.10 | 2,496 |
| 256 | 29,253 | 11.88 | 7,260 | 3,862 | 0.90 | 2,956 |
| 512 | 59,947 | 28.19 | 13,320 | 7,904 | 3.20 | 4,532 |
| 1024 | 114,272 | 80.63 | 39,968 | 16,096 | 12.44 | 10,608 |
| 2048 | 233,647 | 274.37 | 143,404 | 33,426 | 44.43 | 35,184 |

At 2048, user CPU was 0.25 s for AVIF versus 0.04 s for WebP. Prefer WebP
unless the consuming application specifically needs AVIF. The same small
consumer built offline in fresh target directories took 3.95 s for default
WebP and 8.54 s with AVIF added. Executables were 927,456 and 4,787,080
bytes respectively. The compressed formats package grew from about 17 KiB
before AVIF to 19.6 KiB, excluding downloaded dependencies.

## Verification

Run the isolated tests and the extended catalog locally:

```sh
scripts/check_format_features.sh
cargo +1.90.0 test --locked -p hashavatar-formats --no-default-features --features avif
cargo test --locked --release -p hashavatar-formats --all-features -- --include-ignored
```

The matrix checks all 2,015 automatic family/background/frame combinations
against canonical RGBA8 with Heifer's decoder. Separate cases cover opaque,
straight alpha, odd dimensions, 2048 square, malformed rasters, short and
failed writes, invalid counts, metadata and key separation. An independent
local ImageMagick decode compared all 31 families at 129 square, circle
frame, transparent and Ocean backgrounds (62 exact matches). This external
decoder is not a library or CI dependency.

The isolated AVIF tests also ran on WASI via Wasmtime and on AArch64 and
i686 Linux musl via QEMU. Additional compile-only checks covered
`wasm32-unknown-unknown`, Windows x64 MSVC, Apple Silicon macOS and AArch64
Android. These are not browser or device runtime guarantees.
