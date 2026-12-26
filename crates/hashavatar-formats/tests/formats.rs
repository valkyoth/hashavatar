//! Feature, metadata, writer, and decode-to-canonical format evidence.

use std::io::Write;

use hashavatar_core::{
    AvatarBackground, AvatarKind, AvatarRequest, AvatarShape, AvatarStyle, PreparedAvatar,
    ReusableRgbaBuffer,
};
use hashavatar_formats::{
    AvatarOutputFormat, EncoderBuildId, FormatError, encode, encode_to_writer,
    encode_to_writer_with_scratch,
};

fn prepared(background: AvatarBackground) -> Result<PreparedAvatar, hashavatar_core::AvatarError> {
    let style = AvatarStyle::new(AvatarKind::Dragon, background, AvatarShape::Squircle);
    AvatarRequest::new(96, 80, 11, b"format-fixture", style)?.prepare()
}

#[test]
fn format_metadata_and_keys_are_typed_and_deterministic() -> Result<(), Box<dyn std::error::Error>>
{
    let prepared = prepared(AvatarBackground::Ocean)?;
    for format in AvatarOutputFormat::ALL
        .iter()
        .copied()
        .filter(|format| format.is_enabled())
    {
        let first = encode(&prepared, format)?;
        let second = encode(&prepared, format)?;
        assert_eq!(first.bytes(), second.bytes());
        assert_eq!(first.metadata(), second.metadata());
        assert_eq!(first.metadata().encoded_len(), first.bytes().len());
        assert_eq!(first.metadata().media_type(), format.media_type());
        assert_eq!(first.metadata().extension(), format.extension());
        let build_a = first
            .metadata()
            .build_key(EncoderBuildId::from_bytes([1_u8; 32]))?;
        let build_b = first
            .metadata()
            .build_key(EncoderBuildId::from_bytes([2_u8; 32]))?;
        assert_ne!(build_a, build_b);
        let bytes = first.into_bytes();
        assert_eq!(bytes.capacity(), bytes.len(), "{format:?}");
    }
    Ok(())
}

#[test]
fn disabled_formats_fail_before_rendering_or_writing() -> Result<(), Box<dyn std::error::Error>> {
    let prepared = prepared(AvatarBackground::Ocean)?;
    for format in AvatarOutputFormat::ALL
        .iter()
        .copied()
        .filter(|format| !format.is_enabled())
    {
        assert!(matches!(encode(&prepared, format),
            Err(FormatError::FormatDisabled { format: rejected }) if rejected == format
        ));
        let mut output = Vec::new();
        assert!(matches!(
            encode_to_writer(&prepared, format, &mut output),
            Err(FormatError::FormatDisabled { format: rejected }) if rejected == format
        ));
        assert!(output.is_empty());
    }
    Ok(())
}

#[test]
fn reusable_format_scratch_preserves_encoded_output() -> Result<(), Box<dyn std::error::Error>> {
    let prepared = prepared(AvatarBackground::Ocean)?;
    let Some(format) = AvatarOutputFormat::ALL
        .iter()
        .copied()
        .find(|format| format.is_enabled())
    else {
        return Ok(());
    };
    let expected = encode(&prepared, format)?;
    let mut scratch = ReusableRgbaBuffer::new();
    let mut output = Vec::new();
    let metadata = encode_to_writer_with_scratch(&prepared, format, &mut scratch, &mut output)?;
    assert_eq!(output, expected.bytes());
    assert_eq!(metadata, expected.metadata());
    assert_eq!(scratch.dimensions(), (96, 80));
    Ok(())
}

#[test]
fn caller_scratch_is_reusable_after_writer_unwind() -> Result<(), Box<dyn std::error::Error>> {
    struct Interrupted;
    impl Write for Interrupted {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            std::panic::resume_unwind(Box::new("writer interrupted"))
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    let first = prepared(AvatarBackground::Ocean)?;
    let next = prepared(AvatarBackground::Transparent)?;
    let mut scratch = ReusableRgbaBuffer::new();
    for format in AvatarOutputFormat::ALL
        .iter()
        .copied()
        .filter(|f| f.is_enabled())
    {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            encode_to_writer_with_scratch(&first, format, &mut scratch, &mut Interrupted)
        }));
        let interrupted = result.err().and_then(|e| e.downcast::<&str>().ok());
        assert_eq!(interrupted.as_deref(), Some(&"writer interrupted"));
        let mut bytes = Vec::new();
        let metadata = encode_to_writer_with_scratch(&next, format, &mut scratch, &mut bytes)?;
        assert_eq!(metadata.encoded_len(), bytes.len());
        assert_eq!(scratch.pixels(), next.render_rgba()?.pixels());
        assert_eq!(bytes, encode(&next, format)?.bytes());
    }
    Ok(())
}

struct FailingWriter;

impl Write for FailingWriter {
    fn write(&mut self, _bytes: &[u8]) -> std::io::Result<usize> {
        Err(std::io::Error::other("intentional writer failure"))
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn writer_failure_is_owned_by_the_format_boundary() -> Result<(), Box<dyn std::error::Error>> {
    let prepared = prepared(AvatarBackground::Ocean)?;
    let Some(format) = AvatarOutputFormat::ALL
        .iter()
        .copied()
        .find(|format| format.is_enabled())
    else {
        return Ok(());
    };
    assert!(matches!(
        encode_to_writer(&prepared, format, &mut FailingWriter),
        Err(FormatError::Write(_))
    ));
    Ok(())
}

#[cfg(feature = "webp")]
#[test]
fn webp_decodes_to_exact_canonical_pixels() -> Result<(), Box<dyn std::error::Error>> {
    lossless_round_trip(
        &prepared(AvatarBackground::Transparent)?,
        AvatarOutputFormat::WebP,
        image::ImageFormat::WebP,
    )
}

#[cfg(feature = "png")]
#[test]
fn png_decodes_to_exact_canonical_pixels() -> Result<(), Box<dyn std::error::Error>> {
    lossless_round_trip(
        &prepared(AvatarBackground::Transparent)?,
        AvatarOutputFormat::Png,
        image::ImageFormat::Png,
    )
}

#[cfg(any(feature = "webp", feature = "png"))]
fn lossless_round_trip(
    prepared: &PreparedAvatar,
    format: AvatarOutputFormat,
    image_format: image::ImageFormat,
) -> Result<(), Box<dyn std::error::Error>> {
    let canonical = prepared.render_rgba()?;
    let encoded = encode(prepared, format)?;
    let decoded = image::load_from_memory_with_format(encoded.bytes(), image_format)?.to_rgba8();
    assert_eq!(decoded.dimensions(), canonical.dimensions());
    assert!(
        decoded.as_raw() == canonical.pixels(),
        "{format:?} {:?}",
        prepared.style()
    );
    Ok(())
}

#[cfg(feature = "jpeg")]
#[test]
fn jpeg_decodes_within_frozen_lossy_evidence_bound() -> Result<(), Box<dyn std::error::Error>> {
    jpeg_round_trip(&prepared(AvatarBackground::Transparent)?)
}

#[cfg(feature = "jpeg")]
fn jpeg_round_trip(prepared: &PreparedAvatar) -> Result<(), Box<dyn std::error::Error>> {
    let canonical = prepared.render_rgba()?;
    let encoded = encode(prepared, AvatarOutputFormat::Jpeg)?;
    let decoded =
        image::load_from_memory_with_format(encoded.bytes(), image::ImageFormat::Jpeg)?.to_rgb8();
    let expected = rgba_over_white(canonical.pixels());
    assert_eq!(decoded.dimensions(), canonical.dimensions());
    let error = mean_absolute_error(decoded.as_raw(), &expected);
    assert!(error <= 10, "JPEG: {error} for {:?}", prepared.style());
    Ok(())
}

#[cfg(feature = "gif")]
#[test]
fn gif_decodes_within_frozen_quantization_evidence_bound() -> Result<(), Box<dyn std::error::Error>>
{
    gif_round_trip(&prepared(AvatarBackground::Light)?)
}

#[cfg(feature = "gif")]
fn gif_round_trip(prepared: &PreparedAvatar) -> Result<(), Box<dyn std::error::Error>> {
    let canonical = prepared.render_rgba()?;
    let encoded = encode(prepared, AvatarOutputFormat::Gif)?;
    let decoded =
        image::load_from_memory_with_format(encoded.bytes(), image::ImageFormat::Gif)?.to_rgba8();
    assert_eq!(decoded.dimensions(), canonical.dimensions());
    let error = mean_absolute_error(decoded.as_raw(), canonical.pixels());
    assert!(error <= 12, "GIF: {error} for {:?}", prepared.style());
    Ok(())
}

#[cfg(feature = "all-formats")]
fn round_trip_all(
    kind: AvatarKind,
    background: AvatarBackground,
    shape: AvatarShape,
) -> Result<(), Box<dyn std::error::Error>> {
    let style = AvatarStyle::automatic(kind, background, shape);
    let seed = u64::from(kind.catalog_id())
        | (u64::from(background.catalog_id()) << 16)
        | (u64::from(shape.catalog_id()) << 32);
    let avatar = AvatarRequest::new(96, 80, seed, b"format-catalog", style)?.prepare()?;
    lossless_round_trip(&avatar, AvatarOutputFormat::WebP, image::ImageFormat::WebP)?;
    lossless_round_trip(&avatar, AvatarOutputFormat::Png, image::ImageFormat::Png)?;
    jpeg_round_trip(&avatar)?;
    gif_round_trip(&avatar)?;
    avif_round_trip(&avatar)
}

#[cfg(feature = "all-formats")]
#[test]
fn each_family_round_trips_with_automatic_layers() -> Result<(), Box<dyn std::error::Error>> {
    for kind in AvatarKind::ALL {
        round_trip_all(kind, AvatarBackground::Transparent, AvatarShape::Hexagon)?;
    }
    Ok(())
}

#[cfg(feature = "all-formats")]
#[test]
#[ignore = "encode and decode all 2,015 family, background and frame combinations"]
fn all_formats_cover_the_complete_catalog() -> Result<(), Box<dyn std::error::Error>> {
    for kind in AvatarKind::ALL {
        for background in AvatarBackground::ALL {
            for shape in AvatarShape::ALL {
                round_trip_all(kind, background, shape)?;
            }
        }
    }
    Ok(())
}

#[cfg(feature = "jpeg")]
fn rgba_over_white(rgba: &[u8]) -> Vec<u8> {
    let mut output = Vec::new();
    for &[red, green, blue, alpha] in rgba.as_chunks::<4>().0 {
        let alpha = u32::from(alpha);
        for channel in [red, green, blue] {
            let value = (u32::from(channel) * alpha + 255 * (255 - alpha) + 127) / 255;
            output.push(u8::try_from(value).unwrap_or_default());
        }
    }
    output
}

#[cfg(any(feature = "jpeg", feature = "gif"))]
fn mean_absolute_error(first: &[u8], second: &[u8]) -> u64 {
    let total = first
        .iter()
        .zip(second.iter())
        .fold(0_u64, |sum, (first, second)| {
            sum.saturating_add(u64::from(first.abs_diff(*second)))
        });
    total / u64::try_from(first.len().max(1)).unwrap_or(1)
}

#[cfg(feature = "avif")]
fn avif_round_trip(prepared: &PreparedAvatar) -> Result<(), Box<dyn std::error::Error>> {
    let canonical = prepared.render_rgba()?;
    let encoded = encode(prepared, AvatarOutputFormat::Avif)?;
    let decoded = heifer::decode(encoded.bytes())?;
    assert_eq!((decoded.width, decoded.height), canonical.dimensions());
    assert!(
        decoded.to_rgba8() == canonical.pixels(),
        "AVIF: {:?}",
        prepared.style()
    );
    Ok(())
}

#[cfg(feature = "avif")]
#[test]
fn avif_preserves_opaque_and_straight_alpha_pixels() -> Result<(), Box<dyn std::error::Error>> {
    for (width, height, background) in [
        (64, 64, AvatarBackground::White),
        (65, 81, AvatarBackground::Transparent),
        (129, 128, AvatarBackground::Ocean),
    ] {
        let style = AvatarStyle::new(AvatarKind::Dragon, background, AvatarShape::Square);
        avif_round_trip(&AvatarRequest::new(width, height, 7, b"avif", style)?.prepare()?)?;
    }
    Ok(())
}

#[cfg(feature = "avif")]
#[test]
#[ignore = "maximum-size AVIF memory and conformance check"]
fn avif_maximum_dimensions() -> Result<(), Box<dyn std::error::Error>> {
    let style = AvatarStyle::automatic(
        AvatarKind::Dragon,
        AvatarBackground::Transparent,
        AvatarShape::Circle,
    );
    avif_round_trip(&AvatarRequest::new(2048, 2048, 7, b"avif", style)?.prepare()?)
}
