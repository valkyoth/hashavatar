//! Generates a minimum-size PPM corpus for accessory and expression review.

mod support;

use std::fs;

use hashavatar::{
    AvatarAccessory, AvatarBackground, AvatarExpression, AvatarKind, AvatarRequest, AvatarShape,
    AvatarStyle,
};

const TILE: usize = 68;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    const OUTPUT: &str = "target/visual-review/layered.ppm";
    let families: Vec<_> = AvatarKind::ALL
        .iter()
        .copied()
        .filter(|kind| kind.capabilities().has_face_anchors())
        .collect();
    let columns = AvatarAccessory::ALL.len() + AvatarExpression::ALL.len();
    let width = columns * TILE;
    let height = families.len() * TILE;
    let mut sheet = support::Sheet::new(width, height);

    for (row, kind) in families.iter().copied().enumerate() {
        for (column, accessory) in AvatarAccessory::ALL.iter().copied().enumerate() {
            let style = AvatarStyle::new(kind, AvatarBackground::Light, AvatarShape::Square)
                .with_accessory(accessory)?;
            render_tile(&mut sheet, row, column, style)?;
        }
        for (index, expression) in AvatarExpression::ALL.iter().copied().enumerate() {
            let style = AvatarStyle::new(kind, AvatarBackground::Light, AvatarShape::Square)
                .with_expression(expression);
            render_tile(&mut sheet, row, AvatarAccessory::ALL.len() + index, style)?;
        }
    }

    fs::create_dir_all("target/visual-review")?;
    fs::write(OUTPUT, sheet.into_ppm())?;
    println!("wrote {OUTPUT}");
    Ok(())
}

fn render_tile(
    sheet: &mut support::Sheet,
    row: usize,
    column: usize,
    style: AvatarStyle,
) -> Result<(), Box<dyn std::error::Error>> {
    let image = AvatarRequest::new(64, 64, 23, b"layered-visual-corpus", style)?
        .prepare()?
        .render_rgba()?;
    let tile_x = column * TILE + 2;
    let tile_y = row * TILE + 2;
    sheet.place(tile_x, tile_y, &image)?;
    Ok(())
}
