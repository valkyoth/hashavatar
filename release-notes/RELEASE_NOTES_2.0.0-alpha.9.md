# Hashavatar 2.0.0-alpha.9

Source-only implementation checkpoint. No tag or crates.io publication.
The facade is `2.0.0-alpha.9`; direct companions are `0.1.0-alpha.9`.

## GPU preflight

- Add [hashavatar-gpu](../crates/hashavatar-gpu/README.md) directly for
  checked resource estimates and capability negotiation on prepared avatars.
  The crate works without an allocator, graphics dependency or adapter.
- Inspect validated drawing operations through core's opt-in `backend-v1`
  feature. Private storage and scene construction remain inaccessible.
- Distinguish missing, lost and unsupported devices. Software adapters
  require permission. CPU fallback is an explicit decision with a reason,
  not an automatic render.
- Test all 2,015 automatic catalog combinations, exact and insufficient
  limits, headless behavior, feature isolation and portable targets.

This milestone does **not** render GPU pixels. The standalone Vulkan trial
checked actual device limits, but the tested provider did not pass dependency
policy. See the [GPU contract](../docs/GPU_CONTRACT.md) for admission work
remaining before execution. CPU artwork, keys, codec defaults and V1 request
documents are unchanged. Rust 1.90 remains the minimum.

GitHub and external validation remain pending on this checkpoint.
