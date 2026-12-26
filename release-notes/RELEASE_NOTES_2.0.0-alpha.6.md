# Hashavatar 2.0.0-alpha.6: Caller-Owned Storage

Source-only implementation stop. No tag or crates.io publication.

## What's New

- `hashavatar-heapless` renders all 31 families into caller memory with no
  global allocator. Use `Workspace` for the full catalog, `Storage<C, P>`
  for a fixed budget, or `prepare_in` for separate initialized slices.
- `storage_requirements` reports exact command, path and tight RGBA8 sizes.
  Insufficient storage returns typed errors without touching pixel output.
  Padding and trailing bytes remain untouched. Stream SVG to a caller sink.
- Both profiles share the scene compiler and CPU/SVG executors. The artwork,
  render contract, cache keys and format defaults from alpha.5 are unchanged.
  Identity and trait inputs stream into SHA-512 without a heap preimage.

## Integration

Use the local facade at `2.0.0-alpha.6` and companions at `0.1.0-alpha.6`.
The facade still uses allocation even without codecs. Core defaults now
enable `alloc`; users disabling defaults must opt back in for owned output.
Use the separate heapless package for allocator-free builds and check Cargo
feature unification. Rust 1.90 remains the MSRV; development uses 1.101.0.

See the [examples](../crates/hashavatar-heapless/README.md) and
[capacity table](../docs/HEAPLESS_CONTRACT.md). Workspace memory excludes
output and ordinary stack frames. Caller storage is not wiped.

## Verification

Coverage includes allocation counters, Cortex-M and Wasm no-allocator link
probes, reuse after errors and unwinding, two additional bounded Kani
harnesses, capacity and padding checks, and byte comparisons with frozen
RGBA8 and SVG across the full explicit catalog. External CI and downstream
approval are separate from local verification.
