# Migrating From 1.x To 2.0

Hashavatar 2.0 intentionally changes API and pixels. The final 1.x renderer is
preserved by `v1.3.1` and `release/1.3`; applications requiring exact 1.x
output should pin `hashavatar = "=1.3.1"` until they deliberately migrate.

Alpha.5 ports the complete 1.3 style catalog to typed canonical composition and
adds the intended prepared-request, key, reusable raster, and established-
format boundaries. Pixels intentionally differ from 1.x, while family-aware
colors and defining silhouettes preserve the recognizable subject and visual
intent of each 1.3 family.

## Alpha.10 Trial

Update exact local pins to `=2.0.0-alpha.10` and `=0.1.0-alpha.10` for direct
companions. Existing CPU applications need no other changes. GPU consumers
should review new `GpuError` variants. Enable `hashavatar-gpu/metal` on macOS
or `hashavatar-gpu/vulkan` on Linux and Windows
for [native execution](GPU_CONTRACT.md); keep GPU images out of CPU caches.

## Alpha.9 Trial

Update exact local pins to `=2.0.0-alpha.9` and `=0.1.0-alpha.9` for direct
companions. No website, codec, schema, artwork or cache migration is needed.
Add `hashavatar-gpu` separately to [inspect GPU requirements](GPU_CONTRACT.md).
There is no GPU rendering feature on the facade.

## Alpha.8 Trial

Update exact local pins to `=2.0.0-alpha.8` and `=0.1.0-alpha.8` for direct
companions. WebP stays the default. Exhaustive matches must handle
`AvatarOutputFormat::Avif` even when disabled. `all-formats` now pulls in
Heifer; select `webp`, `png`, `jpeg` and `gif` explicitly to keep the previous
graph. Review [AVIF memory costs](AVIF_ADMISSION.md) before serving it.
Existing render and semantic format keys do not change. Rotate deployment
build IDs as usual.

## Alpha.7 Trial

Update exact local pins to `=2.0.0-alpha.7` for the facade and
`=0.1.0-alpha.7` for any direct companions. Existing renderers need no
document conversion or cache migration. To exchange rendering requests,
add `hashavatar-schema` with `features = ["serde"]` and use the
[V1 adapter](SCHEMA_CONTRACT.md). Continue to select formats, constrain
dimensions and enforce namespace policy in the application.

## Alpha.6 Trial

Update exact alpha.5 dependency pins to `=2.0.0-alpha.6` for the local facade
and `=0.1.0-alpha.6` for direct companions. Applications using the facade
need no storage changes. Direct core consumers disabling defaults must
enable `alloc` for owned images, SVG strings, reusable buffers and `to_hex`.
For a binary without a global allocator, use the
[caller storage adapter](HEAPLESS_CONTRACT.md) alone. No asset-key or
artwork migration is required from the approved alpha.5 baseline.

## Alpha.5 Trial

Replace the 1.x builder or free function with one prepared request:

```rust
use hashavatar::{
    AvatarBackground, AvatarIdentity, AvatarKind, AvatarRequest, AvatarShape,
    AvatarStyle,
};

let style = AvatarStyle::new(
    AvatarKind::Cat,
    AvatarBackground::Themed,
    AvatarShape::Square,
);
let identity = AvatarIdentity::with_namespace(
    b"tenant-a",
    b"visual-rollout-alpha5",
    b"user-123",
)?;
let prepared = AvatarRequest::builder(identity)
    .size(256, 256)
    .style(style)
    .prepare()?;

let rgba = prepared.render_rgba()?;
let svg = prepared.render_svg()?;

# Ok::<(), hashavatar::AvatarError>(())
```

The identity constructor hashes and releases raw input before request building.
The prepared value owns one validated private scene and can execute canonical
RGBA, SVG, or enabled format output without rehashing. It also exposes
`ResourceBudget`, `IdentityCacheKey`, and `AvatarAssetKey` from the same frozen
tuple. Explicit and automatic layered styles remain available through
`AvatarStyle`, `AccessoryStack`, `ResolvedStyle`, and `LayoutReport`.

The 1.x default build exposed WebP. Alpha.5 restores that user-facing default
through the separate formats crate. PNG/JPEG/GIF remain opt-in with the same
feature names; format and encoded-key types are new and are not 1.x key
compatible. `image::RgbaImage` is no longer part of Hashavatar's public API.

## Refreshing An Alpha.5 Trial

The revised renderer identifies itself as `hashavatar/render/v2-alpha5`.
Identity derivation, catalog IDs and the RGBA8 pixel format have not changed,
but the same request can now produce different artwork. `AvatarAssetKey`
and both encoded asset keys already bind the render contract. If a cache
instead uses only the user ID, request URL or package version, invalidate it
or change its namespace before comparing results. `IdentityCacheKey` alone
is not a rendered-asset key.

For custom overlays, map `layout_report().anchors()` into the centered square
whose side is `min(width, height)`, not the full rectangular canvas.

## Rollout Rules

1. Keep production on pinned 1.3 while testing alpha source locally.
2. Use a new style-version namespace and cache namespace for 2.0 output.
3. Expect all family pixels and SVG to differ from 1.x.
4. Enforce service concurrency from `SceneReport` and application memory
   policy.
5. Test each reviewed alpha implementation-stop commit in `hashavatar-website`.
6. Review complete 1.3-versus-2.0 raster and SVG contact sheets; pixel KATs
   prevent unreviewed drift after that visual acceptance point.
7. Move production only after the required 2.0 package and compatibility
   contracts reach stable.

Do not reuse a 1.x cache key for 2.0 bytes. Alpha.5 typed keys use new domains
and remain prerelease; keep trial output in an isolated cache. A semantic
encoded key binds settings but not exact dependency builds. Bind an
`EncoderBuildId` or hash encoded bytes when cross-deployment byte identity is
required.
