//! Minimal consumer: convert a bounded document, then apply local service policy.
#![forbid(unsafe_code)]

use hashavatar_schema::{AvatarRequestDocumentV1, PreparedAvatar};

fn prepare_for_service(input: &[u8]) -> Result<PreparedAvatar, Box<dyn std::error::Error>> {
    let document = AvatarRequestDocumentV1::from_json(input)?;
    if !document.matches_namespace("public", "v2-alpha3") {
        return Err("unsupported preview namespace".into());
    }
    let (width, height) = document.dimensions();
    if width > 512 || height > 512 {
        return Err("preview exceeds this service's 512-pixel limit".into());
    }
    Ok(document.prepare()?)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let prepared = prepare_for_service(include_bytes!("../schema/example-v1.json"))?;
    if prepared.scene_report().rgba_bytes() != 64 * 80 * 4 {
        return Err("unexpected example raster size".into());
    }
    println!(
        "{}x{} {}",
        prepared.width(),
        prepared.height(),
        prepared.asset_key()
    );
    Ok(())
}
