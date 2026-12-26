//! Cross-crate compatibility and indicative end-to-end rendering timings.
#![forbid(unsafe_code)]

use hashavatar::{AvatarRequest, AvatarStyle};
use hashavatar_formats::{AvatarOutputFormat, encode};
use hashavatar_heapless::Workspace;
use hashavatar_schema::AvatarRequestDocumentV1;
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut storage = Workspace::new();
    for size in [64, 256, 1024, 2048] {
        let style = AvatarStyle::default();
        let doc = AvatarRequestDocumentV1::new(size, size, 7, "public-user", style)?;
        let prepared: hashavatar_core::PreparedAvatar =
            AvatarRequestDocumentV1::from_json(doc.to_json()?.as_bytes())?.prepare()?;
        let req = hashavatar_gpu::Requirements::for_avatar(&prepared)?;
        let request = AvatarRequest::new(size, size, 7, b"public-user", style)?;
        let len = prepared.resource_budget().canonical_rgba_bytes();
        let mut pixels = vec![0; len];
        let now = Instant::now();
        let image = prepared.render_rgba()?;
        let cpu = now.elapsed();
        let now = Instant::now();
        let borrowed = storage.render(&request, &mut pixels)?;
        let caller = now.elapsed();
        assert!(borrowed == image.pixels());
        let encoded = encode(&prepared, AvatarOutputFormat::WebP)?;
        assert_eq!(encoded.metadata().media_type(), "image/webp");
        println!(
            "{size}: cpu={cpu:?}, caller={caller:?}, rgba={len}, GPU buffers={}",
            req.total_bytes()
        );
    }
    Ok(())
}
