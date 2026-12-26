//! Minimal consumer: convert a bounded document, then apply local service policy.
#![forbid(unsafe_code)]

use hashavatar_schema::{AvatarRequestDocumentV1, PreparedAvatar};

fn prepare_for_service(input: &[u8]) -> Result<PreparedAvatar, &'static str> {
    let document =
        AvatarRequestDocumentV1::from_json(input).map_err(|_| "invalid preview request")?;
    if !document.matches_namespace("public", "v2-alpha3") {
        return Err("unsupported preview namespace");
    }
    let (width, height) = document.dimensions();
    if width > 512 || height > 512 {
        return Err("preview exceeds this service's 512-pixel limit");
    }
    document.prepare().map_err(|_| "preview preparation failed")
}

fn main() -> Result<(), &'static str> {
    let prepared = prepare_for_service(include_bytes!("../schema/example-v1.json"))?;
    // Validate the fixture without logging request data or correlatable asset keys.
    if (prepared.width(), prepared.height()) != (64, 80)
        || prepared.scene_report().rgba_bytes() != 64 * 80 * 4
    {
        return Err("unexpected example raster size");
    }
    Ok(())
}
