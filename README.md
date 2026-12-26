<p align="center">
  <b>Canonical deterministic procedural avatars for Rust.</b><br>
  Stateless identity traits, validated fixed-point scenes, bounded CPU rasterization, and SVG from one source of truth.
</p>

<div align="center">
  <a href="https://crates.io/crates/hashavatar">Crates.io</a>
  |
  <a href="https://docs.rs/hashavatar">Docs.rs</a>
  |
  <a href="https://github.com/valkyoth/hashavatar/blob/main/docs/CURRENT_STATUS.md">Current Status</a>
  |
  <a href="https://github.com/valkyoth/hashavatar/blob/main/docs/SECURITY_CONTROLS.md">Security Controls</a>
  |
  <a href="https://github.com/valkyoth/hashavatar/blob/main/docs/MIGRATION_2.0.md">Migration Guide</a>
  |
  <a href="https://github.com/valkyoth/hashavatar/security/policy">Security</a>
</div>

<br>

<p align="center">
  <a href="https://github.com/valkyoth/hashavatar">
    <img src="https://raw.githubusercontent.com/valkyoth/hashavatar/main/.github/images/hashavatar.webp" alt="hashavatar Rust crate overview">
  </a>
</p>

# hashavatar

Generate repeatable avatars from an identifier. Prepare a request once, then
render RGBA pixels, SVG or an encoded image from the same scene. The catalog
includes 31 families, 13 backgrounds, five frames, six palettes, eight
expressions and nine accessories. No external images, fonts or network calls
are needed.

## Quick Start

```toml
[dependencies]
hashavatar = "2.0.0"
```

Generate a 256 × 256 lossless WebP in memory:

```rust
use hashavatar::{
    AvatarBackground, AvatarKind, AvatarRequest, AvatarShape, AvatarStyle,
    formats::{AvatarOutputFormat, encode},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let style = AvatarStyle::new(
        AvatarKind::Dragon,
        AvatarBackground::Starry,
        AvatarShape::Octagon,
    );
    let prepared = AvatarRequest::new(256, 256, 0, b"user-123", style)?.prepare()?;
    let encoded = encode(&prepared, AvatarOutputFormat::WebP)?;

    assert_eq!(encoded.metadata().media_type(), "image/webp");
    assert_eq!(encoded.metadata().encoded_len(), encoded.bytes().len());
    Ok(())
}
```

Use `encoded.bytes()` as the response body and `encoded.metadata().media_type()`
as its content type. For sensitive identifiers, supply a keyed pseudonym
instead of a raw email address or internal ID.

## Prepared Request

Use a tenant and style version to isolate applications. Changing either
changes the identity. The same prepared avatar can produce both pixels and SVG.

```rust
use hashavatar::{
    AvatarBackground, AvatarIdentity, AvatarKind, AvatarRequest, AvatarShape,
    AvatarStyle,
};

fn main() -> Result<(), hashavatar::AvatarError> {
    let style = AvatarStyle::new(
        AvatarKind::Robot,
        AvatarBackground::Ocean,
        AvatarShape::Circle,
    );
    let identity = AvatarIdentity::with_namespace(
        b"tenant-a",
        b"website-v2",
        b"user-123",
    )?;
    let prepared = AvatarRequest::builder(identity)
        .size(256, 256)
        .style(style)
        .prepare()?;

    let report = prepared.scene_report();
    let rgba = prepared.render_rgba()?;
    let svg = prepared.render_svg()?;

    assert_eq!(rgba.dimensions(), (256, 256));
    assert_eq!(rgba.pixels().len(), report.rgba_bytes());
    assert!(svg.starts_with("<svg"));
    Ok(())
}
```

Render into a padded caller-owned surface without modifying padding:

```rust
use hashavatar::{
    AvatarBackground, AvatarKind, AvatarRequest, AvatarShape, AvatarStyle,
    RgbaSurfaceMut,
};

fn main() -> Result<(), hashavatar::AvatarError> {
    let style = AvatarStyle::new(
        AvatarKind::Ghost,
        AvatarBackground::Transparent,
        AvatarShape::Squircle,
    );
    let prepared = AvatarRequest::new(128, 128, 0, b"user-123", style)?.prepare()?;
    let stride = 128 * 4 + 16;
    let mut storage = vec![0_u8; stride * 128];
    let mut surface = RgbaSurfaceMut::new(&mut storage, 128, 128, stride)?;
    prepared.render_into(&mut surface)?;
    let digest = surface.pixel_digest()?;

    assert_eq!(surface.visible_row_bytes(), 128 * 4);
    assert_eq!(digest, prepared.render_rgba()?.pixel_digest()?);
    Ok(())
}
```

Embed multiple deterministic fragments safely by choosing distinct prefixes:

```rust
use hashavatar::{
    AvatarBackground, AvatarKind, AvatarRequest, AvatarShape, AvatarStyle,
    SvgOptions,
};

fn main() -> Result<(), hashavatar::AvatarError> {
    let style = AvatarStyle::new(
        AvatarKind::Planet,
        AvatarBackground::Starry,
        AvatarShape::Hexagon,
    );
    let prepared = AvatarRequest::new(128, 128, 0, b"user-123", style)?.prepare()?;
    let fragment = prepared.render_svg_with(SvgOptions::fragment("profile-avatar")?)?;
    assert!(fragment.starts_with("<g id=\"profile-avatar-scene\">"));
    Ok(())
}
```

## Layered Style

Explicit styles are strict by default. Unsupported face layers, duplicate
slots, and collisions return typed errors before scene execution:

```rust
use hashavatar::{
    AccessoryStack, AvatarAccessory, AvatarBackground, AvatarExpression,
    AvatarKind, AvatarPalette, AvatarRequest, AvatarShape, AvatarStyle,
};

fn main() -> Result<(), hashavatar::AvatarError> {
    let accessories = AccessoryStack::from_slice(&[
        AvatarAccessory::Hat,
        AvatarAccessory::Eyepatch,
        AvatarAccessory::Bowtie,
    ])?;
    let style = AvatarStyle::new(
        AvatarKind::Cat,
        AvatarBackground::Sunrise,
        AvatarShape::Circle,
    )
    .with_palette(AvatarPalette::Gold)
    .with_expression(AvatarExpression::Winking)
    .with_accessories(accessories);
    let prepared = AvatarRequest::new(256, 256, 0, b"user-123", style)?.prepare()?;

    assert_eq!(prepared.resolved_style().accessories().len(), 3);
    assert_eq!(prepared.layout_report().accessory_decision_count(), 3);
    Ok(())
}
```

Up to four accessories fit in a stack. Hats, crowns, and horns share one
slot; bowties and scarves share another. Glasses, an eyepatch, and the
`Cool` expression are mutually exclusive. In the example above, the wink
moves to the uncovered eye. Check `kind.capabilities().has_face_anchors()`
before offering face layers in a picker. The 11 non-face families still
support all palettes, backgrounds, and frames.

The subject scales with the shorter side of the image and stays centered
on rectangular canvases. Circular frames also keep the background within
that centered square. Named palettes vary shades by identity without
changing the selected palette. They do not guarantee unique images.

`AvatarStyle::automatic(...)` derives optional layers from independent labeled
traits and applies a frozen fallback policy. Explicit callers can opt into the
same behavior with `StyleResolutionPolicy::AutomaticFallback`. Every adjusted,
substituted, or rejected request is visible through `LayoutReport`; no layer is
silently skipped. See the [layered style contract](https://github.com/valkyoth/hashavatar/blob/main/docs/LAYERED_STYLE_CONTRACT.md).

`AvatarIdentity` hashes bounded input immediately, redacts `Debug`, and owns a
clear-on-drop digest. `PreparedAvatar` retains the private scene, requested and
resolved styles, layout decisions, resource budget, public named trait samples,
and public correlatable asset keys, but not the raw identifier, tenant,
style-version, or identity digest. `AvatarKind::ALL`,
`AvatarBackground::ALL`, and `AvatarShape::ALL`
provide the frozen catalog order; family capability declarations are available
through `AvatarKind::capabilities()` and `AVATAR_FAMILY_CAPABILITIES`.

## Encoded Formats

WebP is enabled by default. To build with PNG only:

```toml
[dependencies]
hashavatar = { version = "2.0.0", default-features = false, features = ["png"] }
```

| Feature | Default | Contract |
| --- | --- | --- |
| `webp` | Yes | Lossless RGBA WebP |
| `png` | No | Lossless RGBA, best/adaptive settings |
| `jpeg` | No | Quality 92, transparency flattened over white |
| `gif` | No | Single-frame speed-1 palette quantization |
| `avif` | No | Lossless AV1, 8-bit RGB and full transparency support |
| `all-formats` | No | All five formats |

For AVIF alone, use `default-features = false, features = ["avif"]` and
pass `AvatarOutputFormat::Avif` to `encode`. AVIF uses substantially more
memory and CPU than WebP for the same pixels. Even writer output buffers
the whole AVIF file before the first write. See the [measurements](https://github.com/valkyoth/hashavatar/blob/main/docs/AVIF_ADMISSION.md).

`encode_to_writer` and `encode_to_writer_with_scratch` support caller-owned
output and scratch reuse. Writer errors may leave a partial prefix. Semantic keys bind
the canonical asset and encoder settings; build keys additionally bind a
caller-supplied encoder build ID. See the
[format contract](https://github.com/valkyoth/hashavatar/blob/main/docs/FORMAT_CONTRACT.md).

## Sizing and Caching

Each side must be 64 to 2048 pixels. Identifiers are at most 1024 bytes;
tenant and style components are at most 128 bytes each. A full-size RGBA8
image needs 16 MiB before codec buffers. Use `prepared.scene_report()`
to budget visible bytes and pixel tests before rendering. Bound concurrent
jobs and encoder memory separately.

CPU output is tightly packed RGBA8 with unassociated transparency in sRGB.
Use `pixel_digest()` for visible CPU pixels, not for SVG or compressed bytes.
For cache invalidation, see [key domains](https://github.com/valkyoth/hashavatar/blob/main/docs/DIGEST_AND_DERIVATION_CONTRACT.md)
and [migration](https://github.com/valkyoth/hashavatar/blob/main/docs/MIGRATION_2.0.md).

## Without A Global Allocator

Use the separate `hashavatar-heapless` crate, not the facade with codecs disabled.
It renders the same pixels into buffers you supply.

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

The workspace can be reused. Size it with `Workspace::BYTES`, plus pixel
storage and stack space. Short capacity returns a typed error before any pixel
writes. For smaller workspaces, padded rows, SVG streaming, and Cargo feature
isolation, see the [caller storage contract](https://github.com/valkyoth/hashavatar/blob/main/docs/HEAPLESS_CONTRACT.md).

## Share A Rendering Request

Use `hashavatar-schema` only when applications need to exchange rendering
inputs. The facade and core have no serialization dependency.

```toml
[dependencies]
hashavatar-schema = { version = "2.0.0", features = ["serde"] }
```

```rust
use hashavatar_schema::{AvatarRequestDocumentV1, AvatarStyle};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doc = AvatarRequestDocumentV1::new(96, 96, 7, "public-user", AvatarStyle::default())?;
    let json = doc.to_json()?;
    let request = AvatarRequestDocumentV1::from_json(json.as_bytes())?;
    let prepared = request.prepare()?;
    assert_eq!(prepared.scene_report().rgba_bytes(), 96 * 96 * 4);
    Ok(())
}
```

JSON contains the identifier and namespace. Use a public pseudonym, limit
incoming bytes before buffering, and pass the original bytes to `from_json`
so duplicate keys remain detectable. See the [V1 contract](https://github.com/valkyoth/hashavatar/blob/main/docs/SCHEMA_CONTRACT.md)
and [example document](https://github.com/valkyoth/hashavatar/blob/main/crates/hashavatar-schema/schema/example-v1.json).

## Crates

| Package | Purpose |
| --- | --- |
| `hashavatar` | Recommended facade, default WebP workflow, and common import path |
| `hashavatar-core` | `no_std` identity, catalog, keys, scene, CPU RGBA8, and SVG |
| `hashavatar-heapless` | Caller-owned scene slots, raster scratch, RGBA8 and streamed SVG without allocation |
| `hashavatar-schema` | Bounded V1 rendering requests with optional Serde and JSON Schema |
| `hashavatar-formats` | `std` writer/owned WebP, PNG, JPEG, GIF, and AVIF encoding boundary |
| `hashavatar-gpu` | Portable preflight and optional Metal and Vulkan execution |

### GPU Rendering

GPU execution is opt-in. The [GPU companion](https://github.com/valkyoth/hashavatar/blob/main/crates/hashavatar-gpu/README.md)
supports Metal on macOS and Vulkan on Linux and Windows. Both require
64-bit shader integers. To use the host backend through `hashavatar_gpu::native`:

```toml
[dependencies]
hashavatar = "2.0.0"
hashavatar-gpu = { version = "2.0.0", features = ["metal", "vulkan"] }
```

Budget memory before dispatch and handle fallback explicitly. Only CPU
pixels define the canonical digest. Keep GPU output in a separate cache;
see the [GPU contract](https://github.com/valkyoth/hashavatar/blob/main/docs/GPU_CONTRACT.md).

## Security Boundaries

Hashavatar creates public visual artifacts; it is not an authentication or
password-hashing system. SHA-512 separates bounded namespace and identity
components but does not stop offline guessing of low-entropy identifiers.
Applications handling sensitive email addresses, usernames, or internal IDs
should pass a domain-separated keyed pseudonym rather than the original value.

Hash inputs are streamed. `sanitization` guards derived digest storage, reusable
Hashavatar-owned RGBA storage, failed owned-encoding buffers, and JPEG
conversion scratch. Successful RGBA, SVG, and encoded bytes are caller-owned
public output. Codec-owned buffers cannot be wiped by Hashavatar. Hashing
time can reveal bounded input length, and render time can reveal visual
complexity. See [Security Controls](https://github.com/valkyoth/hashavatar/blob/main/docs/SECURITY_CONTROLS.md) for exact
guarantees and accepted limitations.

## Rust Version Support

| Rust | Workspace coverage |
| --- | --- |
| `1.90.0` | MSRV. CI checks all targets with all features and with default features disabled. |
| `1.91.0` - `1.100.1` | Local compatibility builds with all workspace features. |
| `1.101.0` | Pinned development and release toolchain. |

## Verification

From a repository checkout, run `scripts/checks.sh` for standard checks.
[Kani](https://github.com/valkyoth/hashavatar/blob/main/docs/KANI.md) checks bounded arithmetic, capacity and admission rules.
With the pinned verifier installed, run `scripts/check_kani.sh --required`.
See [catalog coverage](https://github.com/valkyoth/hashavatar/blob/main/docs/CATALOG_CONTRACT.md#verification) for the longer
pixel and SVG comparisons.

## License

Licensed under either [Apache License 2.0](https://github.com/valkyoth/hashavatar/blob/main/LICENSE-APACHE) or
[MIT](https://github.com/valkyoth/hashavatar/blob/main/LICENSE-MIT), at your option.
