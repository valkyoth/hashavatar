<p align="center">
  <b>GPU preflight for Hashavatar.</b><br>
  Inspect scene requirements and choose a fallback policy before dispatch.
</p>

<div align="center">
  <a href="https://github.com/valkyoth/hashavatar">Hashavatar</a>
  |
  <a href="https://docs.rs/hashavatar-gpu">Docs.rs</a>
  |
  <a href="https://github.com/valkyoth/hashavatar/blob/main/docs/CURRENT_STATUS.md">Current Status</a>
  |
  <a href="https://github.com/valkyoth/hashavatar/blob/main/docs/SECURITY_CONTROLS.md">Security Controls</a>
</div>

<br>

<p align="center">
  <a href="https://github.com/valkyoth/hashavatar">
    <img src="https://raw.githubusercontent.com/valkyoth/hashavatar/main/.github/images/hashavatar.webp" alt="hashavatar Rust crate overview">
  </a>
</p>

# hashavatar-gpu

This optional `no_std` crate checks a prepared avatar against a caller's
backend and device limits. **Alpha.9 plans work; it does not render on a GPU.**
No graphics library, device handle, allocator or driver is required.

```toml
[dependencies]
hashavatar-core = { path = "../hashavatar/crates/hashavatar-core", default-features = false }
hashavatar-gpu = { path = "../hashavatar/crates/hashavatar-gpu" }
```

## Handle a headless host

```rust
use hashavatar_core::{AvatarRequest, AvatarStyle, AvatarKind, AvatarBackground, AvatarShape};
use hashavatar_gpu::{Requirements, DeviceStatus, Policy, Fallback, Decision, GpuError};

let style = AvatarStyle::new(AvatarKind::Robot, AvatarBackground::Ocean, AvatarShape::Circle);
let avatar = AvatarRequest::new(256, 256, 7, b"example", style)?.prepare()?;
let requirements = Requirements::for_avatar(&avatar)?;
assert_eq!(requirements.workgroups(), [32, 32]);

let policy = Policy {
    max_total_bytes: 32 * 1024 * 1024,
    allow_software: false,
    fallback: Fallback::AllowCpu,
};
let decision = requirements.negotiate(DeviceStatus::NoAdapter, policy)?;
assert_eq!(decision, Decision::UseCpu(GpuError::NoAdapter));
# Ok::<(), Box<dyn std::error::Error>>(())
```

Use `Fallback::Deny` to return the error instead. Neither policy executes
CPU work; the caller decides whether to render using core. A software
graphics adapter is a separate opt-in, not CPU fallback.

## Inspect a selected device

Pass `DeviceStatus::Available(DeviceProfile { ... })` with the actual
granted device limits and the translator's supported drawing features.
`Features::ALL` is a claim about a complete translator, not a way to
discover driver capabilities. An adapter alone does not establish support.

`Decision::Compatible` means only that the supplied snapshot meets the
requested dimensions, protocol, operations, nesting, buffer and dispatch
limits. Recheck after device changes. `Requirements::total_bytes()` covers
logical scene, output and readback buffers, not driver memory, host copies
or concurrent jobs. Only the CPU renderer supplies canonical pixel digests.

See the [GPU contract](https://github.com/valkyoth/hashavatar/blob/main/docs/GPU_CONTRACT.md)
and [security controls](https://github.com/valkyoth/hashavatar/blob/main/docs/SECURITY_CONTROLS.md).

## License

Licensed under either Apache-2.0 or MIT, at your option.
