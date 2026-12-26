//! Generates a dependency-free PPM contact sheet for complete catalog review.

mod support;

use std::fs;

use hashavatar::{AvatarBackground, AvatarKind, AvatarRequest, AvatarShape, AvatarStyle};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    const OUTPUT_DIRECTORY: &str = "target/visual-review";
    const OUTPUT: &str = "target/visual-review/catalog.ppm";
    const AVATAR: u32 = 88;
    const TILE: usize = 96;
    const COLUMNS: usize = 6;
    let rows = AvatarKind::ALL.len().div_ceil(COLUMNS);
    let width = COLUMNS * TILE;
    let height = rows * TILE;
    let mut sheet = support::Sheet::new(width, height);

    for (index, kind) in AvatarKind::ALL.iter().copied().enumerate() {
        let style = AvatarStyle::new(kind, AvatarBackground::Themed, AvatarShape::Squircle);
        let image = AvatarRequest::new(AVATAR, AVATAR, 7, b"catalog-sheet", style)?
            .prepare()?
            .render_rgba()?;
        let tile_x = (index % COLUMNS) * TILE + 4;
        let tile_y = (index / COLUMNS) * TILE + 4;
        sheet.place(tile_x, tile_y, &image)?;
    }

    fs::create_dir_all(OUTPUT_DIRECTORY)?;
    fs::write(OUTPUT, sheet.into_ppm())?;
    println!("wrote {OUTPUT}");
    Ok(())
}
