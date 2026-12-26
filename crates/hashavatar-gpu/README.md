<p align="center">
  <b>GPU rendering for Hashavatar.</b><br>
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

The default `no_std` planner needs no graphics library, device or allocator.
For blocking compute, enable `metal` on macOS or `vulkan` on Linux or Windows.
Neither feature is enabled through the Hashavatar facade.

```toml
[dependencies]
hashavatar-core = { version = "2.0.0", default-features = false }
hashavatar-gpu = "2.0.0"
```

## Handle a headless host

```rust
use hashavatar_core::{AvatarRequest, AvatarStyle, AvatarKind, AvatarBackground, AvatarShape};
use hashavatar_gpu::{Requirements, DeviceStatus, Policy, Fallback, Decision, GpuError};

fn main() -> Result<(), Box<dyn std::error::Error>> {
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
    Ok(())
}
```

Use `Fallback::Deny` to return the error instead. Neither policy executes
CPU work; the caller decides whether to render using core. A software
graphics adapter is a separate opt-in, not CPU fallback.

## Render on hardware

Add `features = ["metal"]` to the GPU dependency above on macOS, or
`features = ["vulkan"]` on Linux and Windows. A cross-platform application
can enable both. The `native` module selects only the host backend. It is
also available as `metal` on macOS or `vulkan` on Linux and Windows.

Choose a trusted adapter with 64-bit shader integers once, then reuse the
renderer on a dedicated worker:

```rust,no_run
use hashavatar_core::{AvatarRequest, AvatarStyle, AvatarKind, AvatarBackground, AvatarShape};
use hashavatar_gpu::{AdapterKind, Fallback, GpuError, Policy, native::{Adapter, Outcome}};
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let adapter = Adapter::enumerate().into_iter()
        .find(|a| a.kind() == AdapterKind::Hardware && a.supports_shader_int64())
        .ok_or(GpuError::NoAdapter)?;
    let mut renderer = adapter.open()?;
    let style = AvatarStyle::new(AvatarKind::Robot, AvatarBackground::Ocean, AvatarShape::Circle);
    let avatar = AvatarRequest::new(256, 256, 7, b"example", style)?.prepare()?;
    let policy = Policy {
        max_total_bytes: 4 * 1024 * 1024,
        allow_software: false,
        fallback: Fallback::AllowCpu,
    };
    match renderer.render(&avatar, policy, Duration::from_secs(5))? {
        Outcome::Rendered(image) => assert_eq!(image.pixels().len(), 256 * 256 * 4),
        Outcome::UseCpu(reason) => {
            // Queue separately budgeted CPU work here, or propagate the reason.
            return Err(reason.into());
        }
    }
    Ok(())
}
```

The timeout limits the completion wait, not driver calls or cancellation.
Reopen after execution failure. The tightly packed RGBA8 result is public
and noncanonical. Keep it separate from CPU cache entries. To try the
packaged example, which prefers hardware but permits software adapters:

```sh
# macOS
cargo run --locked --release -p hashavatar-gpu --features metal --example render
# Linux or Windows
cargo run --locked --release -p hashavatar-gpu --features vulkan --example render
```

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
See [third-party notices](https://github.com/valkyoth/hashavatar/blob/main/crates/hashavatar-gpu/THIRD_PARTY_NOTICES.md) for the optional provider.
