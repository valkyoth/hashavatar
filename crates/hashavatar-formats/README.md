<p align="center">
  <b>Feature-gated established image encoders for Hashavatar.</b><br>
  Canonical core pixels in; typed WebP, PNG, JPEG, GIF, or AVIF assets out.
</p>

<div align="center">
  <a href="https://github.com/valkyoth/hashavatar">Hashavatar</a>
  |
  <a href="https://docs.rs/hashavatar-formats">Docs.rs</a>
  |
  <a href="https://github.com/valkyoth/hashavatar/blob/main/docs/FORMAT_CONTRACT.md">Format Contract</a>
  |
  <a href="https://github.com/valkyoth/hashavatar/blob/main/docs/SECURITY_CONTROLS.md">Security Controls</a>
</div>

<br>

<p align="center">
  <a href="https://github.com/valkyoth/hashavatar">
    <img src="https://raw.githubusercontent.com/valkyoth/hashavatar/main/.github/images/hashavatar.webp" alt="hashavatar Rust crate overview">
  </a>
</p>

# hashavatar-formats

`hashavatar-formats` isolates standard-library codec dependencies from the
portable `hashavatar-core` renderer. Most applications should enable formats
through the `hashavatar` facade.

Use the facade for most applications, or depend on the encoder directly:

```toml
[dependencies]
hashavatar-formats = "2.0.0"
```

## Example

```rust
use hashavatar_core::{
    AvatarBackground, AvatarIdentity, AvatarKind, AvatarRequest, AvatarShape,
    AvatarStyle,
};
use hashavatar_formats::{AvatarOutputFormat, encode};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let identity = AvatarIdentity::new(b"user-123")?;
    let style = AvatarStyle::new(
        AvatarKind::Robot,
        AvatarBackground::Ocean,
        AvatarShape::Circle,
    );
    let prepared = AvatarRequest::builder(identity)
        .size(256, 256)
        .style(style)
        .prepare()?;
    let encoded = encode(&prepared, AvatarOutputFormat::WebP)?;

    assert_eq!(encoded.metadata().media_type(), "image/webp");
    assert!(!encoded.bytes().is_empty());
    Ok(())
}
```

The default feature enables lossless WebP. `png`, `jpeg`, `gif`, and `avif` are
explicit features; `all-formats` enables all five. JPEG deterministically
composites transparent pixels over white. GIF performs palette quantization. Codec-owned
temporary buffers cannot be sanitized or completely bounded by this crate.

## Features

| Feature | Default | Encoding contract |
| --- | --- | --- |
| `webp` | Yes | Lossless RGBA WebP |
| `png` | No | Lossless RGBA, best compression and adaptive filtering |
| `jpeg` | No | Quality 92 after integer compositing over white |
| `gif` | No | One speed-1 quantized palette frame |
| `avif` | No | Lossless 8-bit AV1, identity matrix with full transparency support, one thread |
| `all-formats` | No | Enables all established codecs |

Format enum variants remain available in every build. Selecting a disabled
variant returns `FormatError::FormatDisabled` before rendering or writing.

## Lossless AVIF

Enable `avif` explicitly. Disable default features to omit WebP. The AVIF
encoder completes the entire file in memory before calling a writer, so a
disconnected client cannot interrupt compression. Budget for the whole file
and codec working memory in addition to the canonical raster.

```rust
use hashavatar_core::{AvatarBackground, AvatarKind, AvatarRequest, AvatarShape, AvatarStyle};
use hashavatar_formats::{AvatarOutputFormat, FormatResourceBudget, encode};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let style = AvatarStyle::new(AvatarKind::Robot, AvatarBackground::Transparent, AvatarShape::Circle);
    let prepared = AvatarRequest::new(128, 128, 7, b"example", style)?.prepare()?;
    let format = AvatarOutputFormat::Avif;
    if format.is_enabled() {
        let budget = FormatResourceBudget::for_avatar(&prepared, format);
        assert!(budget.buffers_encoded_file());
        let file = encode(&prepared, format)?;
        assert_eq!(file.metadata().media_type(), "image/avif");
    }
    Ok(())
}
```

## Writer And Key Boundary

`encode` returns owned bytes and immutable metadata. `encode_to_writer`
writes to `std::io::Write`; failures may leave a partial prefix in the
caller-owned writer. `encode_to_writer_with_scratch` additionally reuses a
`ReusableRgbaBuffer` supplied by the caller.

`SemanticEncodedAssetKey` binds the canonical asset and semantic encoder
settings. `BuildEncodedAssetKey` additionally binds a caller-provided
`EncoderBuildId`. Use the build-bound key or hash final bytes when exact output
identity must survive dependency or toolchain changes.

## Security And Resources

- Canonical rendering and dimension validation remain in `hashavatar-core`.
- Hashavatar-owned failed output, reusable RGBA, and JPEG conversion buffers
  are sanitized; successful output is caller-owned public data.
- `FormatResourceBudget` reports canonical and Hashavatar-owned conversion
  storage. Upstream codec scratch is not completely bounded.
- Applications serving untrusted traffic must limit concurrent renders and
  include encoded output, codec scratch, and network buffers in admission.
- WebP, PNG and AVIF are lossless. JPEG and GIF are deterministic only within the
  admitted provider/settings build and have explicit lossy semantics.

See the workspace [format contract](https://github.com/valkyoth/hashavatar/blob/main/docs/FORMAT_CONTRACT.md),
[security controls](https://github.com/valkyoth/hashavatar/blob/main/docs/SECURITY_CONTROLS.md),
and [current status](https://github.com/valkyoth/hashavatar/blob/main/docs/CURRENT_STATUS.md).

## License

Licensed under either Apache-2.0 or MIT, at your option.
