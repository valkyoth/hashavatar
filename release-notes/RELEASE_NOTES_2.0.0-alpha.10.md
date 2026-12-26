# Hashavatar 2.0.0-alpha.10

Source-only implementation checkpoint. No tag or crates.io publication.
The facade is `2.0.0-alpha.10`; direct companions are `0.1.0-alpha.10`.

## Optional Metal and Vulkan rendering

- Enable `hashavatar-gpu/metal` on macOS or `hashavatar-gpu/vulkan` on
  Linux and Windows. Both use `hashavatar_gpu::native` and require
  64-bit shader integers. The planner still needs neither a graphics runtime nor an allocator.
- Choose the adapter, logical buffer budget, wait timeout and fallback policy.
  Reuse one queue and pipeline serially. A failure never returns partial pixels
  or starts CPU rendering.
- Keep GPU RGBA8 separate from canonical CPU results. The differential suite
  compares 25,537 renders per supported adapter, including every family,
  boundary dimensions, nonaligned rows and layered styles. The Apple M2 Pro
  (Metal), Radeon RX 9070 XT and llvmpipe (Vulkan) matched every CPU byte.
- Review [provider requirements and dependency exceptions](../docs/GPU_CONTRACT.md)
  before deployment. See the [example](../crates/hashavatar-gpu/examples/render.rs).

Update exact local pins together. No facade changes are required beyond the
version. CPU and SVG artwork, keys, codec defaults, schema and Rust 1.90
minimum are unchanged. GitHub and external validation are pending.
