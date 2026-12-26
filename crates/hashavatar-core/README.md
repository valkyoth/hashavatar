<p align="center">
  <b>Canonical fixed-point rendering core for Hashavatar.</b><br>
  Bounded identity input, stateless trait derivation, one validated scene, and deterministic CPU/SVG execution.
</p>

<div align="center">
  <a href="https://github.com/valkyoth/hashavatar">Hashavatar</a>
  |
  <a href="https://docs.rs/hashavatar-core">Docs.rs</a>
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

# hashavatar-core

`hashavatar-core` contains the canonical safe-Rust renderer used by the
Hashavatar 2.0 work. Alpha.5 finalizes the portable prepared-request boundary:
owned redacted identities, public typed asset keys, resource budgets, reusable
RGBA storage, bounded layered styles, and all 31 existing families. Every
family and layer compiles to validated fixed-point primitives shared by exact
CPU compositing and SVG documents/fragments.

Most applications should use the `hashavatar` facade. This companion crate is
not published during the 2.0 alpha, beta, or release-candidate cycle.

```toml
[dependencies]
hashavatar-core = { path = "../hashavatar/crates/hashavatar-core" }
```

## Example

```rust
use hashavatar_core::{
    AvatarAccessory, AvatarBackground, AvatarExpression, AvatarIdentity,
    AvatarKind, AvatarPalette, AvatarRequest, AvatarShape, AvatarStyle,
};

let style = AvatarStyle::new(
    AvatarKind::Dragon,
    AvatarBackground::Starry,
    AvatarShape::Octagon,
)
.with_palette(AvatarPalette::DeepSeaBlue)
.with_expression(AvatarExpression::Happy)
.with_accessory(AvatarAccessory::Halo)?;
let identity = AvatarIdentity::new(b"user-123")?;
let prepared = AvatarRequest::builder(identity)
    .size(256, 256)
    .style(style)
    .prepare()?;
let image = prepared.render_rgba()?;
let svg = prepared.render_svg()?;

assert_eq!(image.dimensions(), (256, 256));
assert_eq!(image.pixels().len(), 256 * 256 * 4);
assert!(svg.starts_with("<svg "));
assert_eq!(prepared.style(), style);
# Ok::<(), hashavatar_core::AvatarError>(())
```

## Current Boundary

- `no_std` with `alloc`; no `image`, codec, filesystem, clock, entropy, thread,
  network, web, or async dependency.
- Input dimensions and identity/namespace lengths are bounded before work.
- Raw identity and namespace bytes are not retained by owned requests or
  prepared avatars; identity `Debug` output is redacted.
- Trait values are independently derived with labeled SHA-512 calls rather
  than a mutable RNG stream.
- Scene storage and fixed-point types stay private. The optional
  `backend-v1` feature exposes `PreparedAvatar::backend_scene_v1()` for
  read-only inspection after validation. It adds no graphics dependency
  or allocation. See the [protocol](https://github.com/valkyoth/hashavatar/blob/main/docs/GPU_CONTRACT.md).
- CPU RGBA8 and SVG consume the same immutable scene.
- Every built-in family, background, and frame compiles into that scene.
- Fixed-capacity typed accessories, expressions, and integer palette roles
  resolve before compilation with immutable decision reporting.
- Explicit incompatibilities fail closed; automatic substitutions and
  rejections are deterministic and visible through `LayoutReport`.
- Caller-provided strided surfaces preserve padding and share the owned-image
  executor.
- `ReusableRgbaBuffer` provides fallible allocation reuse and sanitizes its
  Hashavatar-owned allocation on drop.
- Pixel digests exclude padding and bind the dimensions and pixel contract ID.
- Typed identity/avatar keys bind the validated identity, dimensions, seed,
  resolved style, catalog, render contract, and pixel contract.
- Returned pixels and SVG belong to the caller and are not secret containers.

Codecs and `std::io::Write` live only in `hashavatar-formats`; this crate has no
`image` dependency. The default `alloc` feature enables owned images, strings and
reusable buffers. Disable defaults for surfaces and streamed SVG; enable
`heapless` for explicit scene storage or use the
[workspace adapter](https://github.com/valkyoth/hashavatar/tree/main/crates/hashavatar-heapless).
APIs are provisional; artwork is frozen through 2.0.0.

See the workspace [security controls](https://github.com/valkyoth/hashavatar/blob/main/docs/SECURITY_CONTROLS.md),
[current status](https://github.com/valkyoth/hashavatar/blob/main/docs/CURRENT_STATUS.md),
and [stability policy](https://github.com/valkyoth/hashavatar/blob/main/docs/STABILITY.md).

## License

Licensed under either Apache-2.0 or MIT, at your option.
