//! AVIF features, writer semantics and resource accounting.
#![cfg(feature = "avif")]

use hashavatar_core::{
    AvatarBackground, AvatarKind, AvatarRequest, AvatarShape, AvatarStyle, ReusableRgbaBuffer,
};
use hashavatar_formats::{
    AlphaSupport, AvatarOutputFormat, FormatError, FormatResourceBudget, encode,
    encode_to_writer_with_scratch,
};
use std::io::{self, Write};

const AVIF: AvatarOutputFormat = AvatarOutputFormat::Avif;

struct ShortWriter {
    bytes: Vec<u8>,
    end: Option<io::ErrorKind>,
}

impl Write for ShortWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if let Some(kind) = self.end
            && !self.bytes.is_empty()
        {
            return match kind {
                io::ErrorKind::WriteZero => Ok(0),
                io::ErrorKind::InvalidData => Ok(bytes.len() + 1),
                _ => Err(kind.into()),
            };
        }
        let count = bytes.len().min(7);
        self.bytes.extend(bytes.iter().take(count));
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn avif_metadata_and_partial_writes() -> Result<(), Box<dyn std::error::Error>> {
    let style = AvatarStyle::automatic(
        AvatarKind::Dragon,
        AvatarBackground::Transparent,
        AvatarShape::Circle,
    );
    let prepared = AvatarRequest::new(65, 67, 7, b"avif", style)?.prepare()?;
    let budget = FormatResourceBudget::for_avatar(&prepared, AVIF);
    assert_eq!(budget.canonical_rgba_bytes(), 65 * 67 * 4);
    assert_eq!(budget.hashavatar_scratch_bytes(), 0);
    assert!(!budget.codec_scratch_is_bounded());
    assert!(budget.buffers_encoded_file());
    assert!(
        !FormatResourceBudget::for_avatar(&prepared, AvatarOutputFormat::WebP)
            .buffers_encoded_file()
    );
    let owned = encode(&prepared, AVIF)?;
    let meta = owned.metadata();
    assert_eq!(meta.resource_budget(), budget);
    assert_eq!(AVIF.catalog_id(), 4);
    assert!(AVIF.is_lossless());
    assert_eq!(meta.media_type(), "image/avif");
    assert_eq!(meta.extension(), "avif");
    assert_eq!(meta.alpha_support(), AlphaSupport::Full);
    assert_eq!(
        meta.encoder_contract_id(),
        "hashavatar/avif-lossless-gbr8-fast/v1"
    );
    assert_eq!(meta.encoder_provider(), "heifer/1.10.0");
    assert_eq!(owned.bytes().get(4..12), Some(b"ftypavif".as_slice()));
    #[cfg(feature = "webp")]
    assert_ne!(
        meta.semantic_key(),
        encode(&prepared, AvatarOutputFormat::WebP)?
            .metadata()
            .semantic_key()
    );

    let mut scratch = ReusableRgbaBuffer::new();
    for kind in [
        io::ErrorKind::BrokenPipe,
        io::ErrorKind::WriteZero,
        io::ErrorKind::InvalidData,
    ] {
        let mut partial = ShortWriter {
            bytes: Vec::new(),
            end: Some(kind),
        };
        let result = encode_to_writer_with_scratch(&prepared, AVIF, &mut scratch, &mut partial);
        assert!(matches!(result, Err(FormatError::Write(err)) if err.kind() == kind));
        assert_eq!(partial.bytes.len(), 7);
        assert!(owned.bytes().starts_with(&partial.bytes));
    }
    let mut writer = ShortWriter {
        bytes: Vec::new(),
        end: None,
    };
    let streamed = encode_to_writer_with_scratch(&prepared, AVIF, &mut scratch, &mut writer)?;
    assert_eq!(streamed, meta);
    assert_eq!(writer.bytes, owned.bytes());
    assert_eq!(scratch.pixels(), prepared.render_rgba()?.pixels());
    Ok(())
}
