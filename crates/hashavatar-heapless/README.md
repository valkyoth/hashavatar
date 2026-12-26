<p align="center">
  <b>Hashavatar rendering without a global allocator.</b><br>
  Reusable caller storage, canonical RGBA8 pixels, and streamed SVG.
</p>

<div align="center">
  <a href="https://github.com/valkyoth/hashavatar">Hashavatar</a>
  |
  <a href="https://docs.rs/hashavatar-heapless">Docs.rs</a>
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

# hashavatar-heapless

Use this optional `no_std` companion for embedded and WebAssembly consumers
that supply their own storage. It uses the same fixed-point scene compiler
and renderer as the facade, without codecs or a fallback allocation.
For owned images and in-memory encoding, use the `hashavatar` facade.

## Render Into A Buffer

```toml
[dependencies]
hashavatar-heapless = "2.0.0"
```

```rust
use hashavatar_heapless::{AvatarRequest, AvatarStyle, Workspace};

fn main() -> Result<(), hashavatar_heapless::AvatarError> {
    let request = AvatarRequest::new(64, 64, 7, b"example", AvatarStyle::default())?;
    let mut workspace = Workspace::new();
    let mut pixels = [0; 64 * 64 * 4];
    let rgba = workspace.render(&request, &mut pixels)?;
    assert_eq!(rgba.len(), 16_384);
    Ok(())
}
```

Reuse `workspace` for subsequent requests. The returned bytes borrow only
`pixels`. For padded rows use `RgbaSurfaceMut` and `Workspace::render_into`.
To stream SVG, call `workspace.prepare(&request)?.write_svg(&mut sink, options)`
with a nonallocating `core::fmt::Write` destination.

## Plan Storage

`Workspace` covers the catalog. For smaller devices use `family_capacity`
or size each request with `storage_requirements`. This example supplies
initialized slots separately; no mutable graphics commands are exposed.

```rust
use hashavatar_heapless::{AvatarRequest, AvatarStyle, CommandSlot, PathSlot,
    RasterScratch, MAX_COMMANDS, MAX_PATHS};

fn main() -> Result<(), hashavatar_heapless::AvatarError> {
    let request = AvatarRequest::new(64, 64, 7, b"example", AvatarStyle::default())?;
    let need = request.storage_requirements()?;
    let mut commands = [CommandSlot::EMPTY; MAX_COMMANDS];
    let mut paths = [PathSlot::EMPTY; MAX_PATHS];
    let mut scratch = RasterScratch::new();
    let scene = request.prepare_in(&mut commands, &mut paths, &mut scratch)?;
    assert_eq!(scene.scene_report().command_count(), need.commands);
    assert_eq!(scene.scene_report().path_count(), need.paths);
    Ok(())
}
```

Short storage returns `SceneCapacityExceeded` with both required counts.
A short tight raster returns `PixelCapacityExceeded`. Neither changes pixels.
Storage, scratch and output are caller-owned, not wiped. Budget output and
call-stack space separately from `Workspace::BYTES`. Check the final binary's
dependency graph: other consumers of core can enable `alloc` via Cargo feature
unification. The facade without codecs still enables allocation.

See the [storage contract](https://github.com/valkyoth/hashavatar/blob/main/docs/HEAPLESS_CONTRACT.md)
for budgets, failure behavior, and verification.

## License

Licensed under either Apache-2.0 or MIT, at your option.
