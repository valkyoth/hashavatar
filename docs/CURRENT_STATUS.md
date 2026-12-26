# Current Status

## Published Line

The latest crates.io release is `hashavatar 1.3.1`. The `v1.3.1` tag and
`release/1.3` branch preserve the final 1.x renderer. That branch accepts
serious security and correctness fixes; new features and intentional visual
changes belong to 2.0.

## Development Line

`main` implements `2.0.0-alpha.10`. This source-only prerelease assembles the
portable core, caller storage, formats provider, schema, GPU companion and facade:

- [GPU preflight and optional Metal and Vulkan rendering](GPU_CONTRACT.md) with
  explicit device selection, resource limits and fallback decisions;
- optional [V1 rendering documents](SCHEMA_CONTRACT.md), bounded JSON
  conversion and a standalone structural schema;
- [allocator-free storage](HEAPLESS_CONTRACT.md) with exact command, path,
  and pixel sizing, streamed SVG, and isolated link and allocation checks;
- stateless, label-separated SHA-512 trait derivation;
- private checked Q16.16 geometry;
- a bounded validated private scene with primitives, paths, clips, opacity,
  gradients, and exact integer compositing;
- one safe-Rust CPU straight-alpha RGBA8 executor;
- owned and caller-provided padded surfaces through the same executor;
- versioned pixel digests over visible rows;
- deterministic SVG documents and fragments from the same scene;
- 31 family compilers, 13 backgrounds, and five frame shapes;
- family-aware default palettes and recognizable 1.3-derived subject geometry;
- immutable family capability declarations and frozen catalog IDs;
- fixed-capacity typed accessory stacks with six admitted semantic slots;
- nine accessory variants, eight expressions, and six integer palettes;
- calibrated integer anchors and transforms for every face-capable family;
- strict typed compatibility/collision errors and opt-in frozen automatic
  fallback;
- immutable resolved styles and complete accepted/adjusted/substituted/rejected
  layout reports;
- transparent surface clearing and rectangle, ellipse, and path clips shared
  by raster and SVG;
- owned redacted identities and a transactional request builder;
- typed identity/avatar asset keys plus catalog and render-contract IDs;
- conservative `ResourceBudget` and sanitized reusable RGBA storage;
- isolated `hashavatar-formats` writer and owned-output APIs;
- default lossless WebP plus explicit PNG, JPEG, GIF, [AVIF](AVIF_ADMISSION.md), and all-format features;
- typed format metadata, alpha capabilities, semantic encoded keys, and
  caller-bound build keys;
- a [catalog test matrix](CATALOG_CONTRACT.md#verification) covering
  7,585,890 explicit styles, 1,830,488 ordered layer requests under each
  policy, and 10,075 format round trips in the extended suite;
- ordered per-family and aggregate debug/release pixel KATs plus parser-backed
  SVG checks;
- focused catalog, layout, surface, SVG-writer, and format/writer fuzz targets
  plus eleven Kani harnesses;
- source-size enforcement at 500 lines per Rust file;
- portable core CI for Cortex-M, WASM, AArch64 Linux, and 32-bit x86 Linux.

The [artwork is frozen](STABILITY.md#artwork-freeze) at `46be99e` through
stable 2.0.0, using `hashavatar/render/v2-alpha5`. Family
geometry and face layers share a centered short-side coordinate system.
Rerender cached previews before visual review; see
[refreshing an alpha.5 trial](MIGRATION_2.0.md#refreshing-an-alpha5-trial).
The paired CPU and SVG review sheets cover the full family catalog, all
single layers, and representative dense stacks.

The [renderer review](../security/pentest/v2.0.0-alpha.5-renderer.md) covers
`813aa0c..46be99e`, not all alpha.5 work since alpha.4. The local website
trial for alpha.5 passed with all three crates unpacked from workspace archives.
The [alpha.6 review](../security/pentest/v2.0.0-alpha.6.md) covers
`9544fcd..47dcfc9`. The [alpha.7 review](../security/pentest/v2.0.0-alpha.7.md)
covers the schema checkpoint. The maintainer confirmed green GitHub checks
for both. The [alpha.8 review](../security/pentest/v2.0.0-alpha.8.md)
covered `f914bb0..100c8fc` and the maintainer confirmed green GitHub checks.
The [alpha.9 review](../security/pentest/v2.0.0-alpha.9.md) covered
`100c8fc..ecac574`. The maintainer confirmed green GitHub checks after
the follow-up CodeQL fix at `55cbabc`. Alpha.10 awaits external validation.

## Prerelease Policy

Alpha, beta, and release-candidate milestones are named commits, not tags or
crates.io releases. `hashavatar-website` follows each exact reviewed commit
through a local or Git dependency. Every milestone receives local release
checks, GitHub CI and CodeQL, downstream integration testing, and a permanent
digest under
[`security/pentest`](../security/pentest/README.md).

## Toolchain

| Item | Version or policy |
| --- | --- |
| MSRV | Rust `1.90.0` |
| Development toolchain | Rust `1.101.0` |
| Workspace resolver | Cargo resolver `3` |
| CodeQL | GitHub default setup |
| Unsafe Rust | Forbidden in first-party library code |
| Alpha.10 identity mode | Domain-separated SHA-512 with owned redacted identity |
| Alpha.10 core outputs | Canonical RGBA8, pixel digest, and semantic SVG |
| Alpha.10 formats | Default WebP; optional PNG, JPEG, and GIF through image 0.25.10; optional AVIF through Heifer 1.10.0 |
| Alpha.10 catalog | 31 families, 13 backgrounds, 5 frames, 9 accessories, 8 expressions, 6 palettes |

Version details live in [release notes](../release-notes/) and the
[changelog](../CHANGELOG.md).
