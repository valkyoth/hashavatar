# Hashavatar 2.0.0

Hashavatar turns one identifier and style into a validated scene. Prepare
once, inspect the resolved layers and budget, then render pixels, encode
an image or write SVG from the same geometry.

## What Changes

- The `hashavatar` facade defaults to lossless WebP. PNG, JPEG, GIF and
  lossless AVIF are optional. Encoders live in `hashavatar-formats`.
  A panicking writer is not called again during encoder cleanup.
- Owned images and SVG strings no longer retain oversized staging buffers.
  Reusable RGBA storage is wiped before replacement and preserves its prior
  pixels if a larger allocation fails.
- `hashavatar-core` supports fixed-point CPU rendering, typed asset keys,
  checked caller surfaces, SVG documents and reusable fragments.
- `hashavatar-heapless` renders into caller storage without a global allocator.
- `hashavatar-schema` provides V1 requests, optional Serde and JSON Schema.
- `hashavatar-gpu` provides portable preflight and optional native Metal
  and Vulkan execution. Only CPU pixels define canonical digests.
- The 31 families support 13 backgrounds, five frames, six palettes and
  compatible combinations of eight expressions and nine accessories.

## Breaking Changes

Replace free-function rendering with `AvatarRequest::prepare`. Styles use
typed stacks and report incompatible layers. Identity derivation uses SHA-512.
Pixels and keys differ from the previous major version. Use a fresh cache
namespace. Public output types no longer require image-library types.
All packages target Rust 1.90 or later.

See the [migration guide](../docs/MIGRATION_2.0.md), [examples](../README.md)
and [verification scope](../docs/VERIFICATION.md).
