//! Generates matching PPM and SVG sheets for layer-placement review.

mod support;

use std::{fmt::Write, fs};

use hashavatar::{
    AccessoryStack, AvatarAccessory, AvatarBackground, AvatarError, AvatarExpression, AvatarKind,
    AvatarPalette, AvatarRequest, AvatarShape, AvatarStyle, SvgOptions,
};

const AVATAR: usize = 96;
const TILE: usize = AVATAR + 8;
const OUTPUT_DIRECTORY: &str = "target/visual-review";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(OUTPUT_DIRECTORY)?;
    let faces: Vec<_> = AvatarKind::ALL
        .iter()
        .copied()
        .filter(|kind| kind.capabilities().has_face_anchors())
        .collect();

    let (ppm, svg) = render_sheet(&faces, AvatarAccessory::ALL.len() + 1, |kind, column| {
        let base = AvatarStyle::new(kind, AvatarBackground::Themed, AvatarShape::Square);
        if column == 0 {
            Ok(base)
        } else {
            base.with_accessory(
                *AvatarAccessory::ALL
                    .get(column - 1)
                    .ok_or(AvatarError::InvalidScene)?,
            )
        }
    })?;
    fs::write("target/visual-review/accessories.ppm", ppm)?;
    fs::write("target/visual-review/accessories.svg", svg)?;

    let (ppm, svg) = render_sheet(&faces, AvatarExpression::ALL.len(), |kind, column| {
        let expression = *AvatarExpression::ALL
            .get(column)
            .ok_or(AvatarError::InvalidScene)?;
        Ok(
            AvatarStyle::new(kind, AvatarBackground::Themed, AvatarShape::Square)
                .with_expression(expression),
        )
    })?;
    fs::write("target/visual-review/expressions.ppm", ppm)?;
    fs::write("target/visual-review/expressions.svg", svg)?;

    let (ppm, svg) = render_sheet(
        &AvatarKind::ALL,
        AvatarPalette::ALL.len(),
        |kind, column| {
            let palette = *AvatarPalette::ALL
                .get(column)
                .ok_or(AvatarError::InvalidScene)?;
            Ok(
                AvatarStyle::new(kind, AvatarBackground::Themed, AvatarShape::Square)
                    .with_palette(palette),
            )
        },
    )?;
    fs::write("target/visual-review/palettes.ppm", ppm)?;
    fs::write("target/visual-review/palettes.svg", svg)?;

    let (ppm, svg) = render_sheet(
        &AvatarKind::ALL,
        AvatarBackground::ALL.len(),
        |kind, column| {
            let background = *AvatarBackground::ALL
                .get(column)
                .ok_or(AvatarError::InvalidScene)?;
            Ok(AvatarStyle::new(kind, background, AvatarShape::Square))
        },
    )?;
    fs::write("target/visual-review/backgrounds.ppm", ppm)?;
    fs::write("target/visual-review/backgrounds.svg", svg)?;

    let (ppm, svg) = render_sheet(&faces, AvatarExpression::ALL.len(), dense_style)?;
    fs::write("target/visual-review/stacks.ppm", ppm)?;
    fs::write("target/visual-review/stacks.svg", svg)?;

    let (ppm, svg) = render_sheet(&AvatarKind::ALL, AvatarShape::ALL.len(), |kind, column| {
        let shape = *AvatarShape::ALL
            .get(column)
            .ok_or(AvatarError::InvalidScene)?;
        Ok(AvatarStyle::automatic(
            kind,
            AvatarBackground::Striped,
            shape,
        ))
    })?;
    fs::write("target/visual-review/automatic.ppm", ppm)?;
    fs::write("target/visual-review/automatic.svg", svg)?;

    let (ppm, svg) = render_requests(&AvatarKind::ALL, 8, |kind, column, size| {
        let style = AvatarStyle::new(kind, AvatarBackground::Themed, AvatarShape::Square);
        AvatarRequest::new(size, size, 7, format!("sample-{column}"), style)
    })?;
    fs::write("target/visual-review/identities.ppm", ppm)?;
    fs::write("target/visual-review/identities.svg", svg)?;
    println!(
        "wrote accessory, expression, palette, background, stack, automatic and identity sheets in {OUTPUT_DIRECTORY}"
    );
    Ok(())
}

fn dense_style(kind: AvatarKind, column: usize) -> Result<AvatarStyle, AvatarError> {
    use AvatarAccessory::*;
    use AvatarBackground as Bg;
    use AvatarShape as Frame;
    let expression = *AvatarExpression::ALL
        .get(column)
        .ok_or(AvatarError::InvalidScene)?;
    let (shape, background, accessories) = match expression {
        AvatarExpression::Default => (
            Frame::Squircle,
            Bg::Themed,
            [Glasses, Hat, Headphones, Halo],
        ),
        AvatarExpression::Happy => (
            Frame::Circle,
            Bg::Dark,
            [Crown, Headphones, Eyepatch, Scarf],
        ),
        AvatarExpression::Grumpy => (
            Frame::Octagon,
            Bg::Grid,
            [Horns, Headphones, Glasses, Bowtie],
        ),
        AvatarExpression::Surprised => (Frame::Square, Bg::White, [Halo, Horns, Eyepatch, Bowtie]),
        AvatarExpression::Sleepy => (Frame::Hexagon, Bg::Ocean, [Crown, Glasses, Scarf, Halo]),
        AvatarExpression::Winking => (
            Frame::Circle,
            Bg::Sunrise,
            [Hat, Bowtie, Headphones, Eyepatch],
        ),
        AvatarExpression::Cool => (Frame::Hexagon, Bg::Starry, [Halo, Crown, Headphones, Scarf]),
        AvatarExpression::Crying => (
            Frame::Squircle,
            Bg::PolkaDot,
            [Hat, Glasses, Headphones, Bowtie],
        ),
    };
    Ok(AvatarStyle::new(kind, background, shape)
        .with_palette(
            *AvatarPalette::ALL
                .get(column % AvatarPalette::ALL.len())
                .ok_or(AvatarError::InvalidScene)?,
        )
        .with_expression(expression)
        .with_accessories(AccessoryStack::from_slice(&accessories)?))
}

fn render_sheet(
    kinds: &[AvatarKind],
    columns: usize,
    style_for: impl Fn(AvatarKind, usize) -> Result<AvatarStyle, AvatarError>,
) -> Result<(Vec<u8>, String), Box<dyn std::error::Error>> {
    render_requests(kinds, columns, |kind, column, size| {
        AvatarRequest::new(
            size,
            size,
            7,
            b"layer-review-sheet",
            style_for(kind, column)?,
        )
    })
}

fn render_requests(
    kinds: &[AvatarKind],
    columns: usize,
    request_for: impl Fn(AvatarKind, usize, u32) -> Result<AvatarRequest, AvatarError>,
) -> Result<(Vec<u8>, String), Box<dyn std::error::Error>> {
    let width = columns * TILE;
    let height = kinds.len() * TILE;
    let size = u32::try_from(AVATAR)?;
    let mut sheet = support::Sheet::new(width, height);
    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}"><rect width="100%" height="100%" fill="#ffffff"/>"##
    );
    for (row, &kind) in kinds.iter().enumerate() {
        for column in 0..columns {
            let prepared = request_for(kind, column, size)?
                .prepare()
                .inspect_err(|err| eprintln!("{kind:?} column {column}: {err}"))?;
            let x = column * TILE + (TILE - AVATAR) / 2;
            let y = row * TILE + (TILE - AVATAR) / 2;
            sheet.place(x, y, &prepared.render_rgba()?)?;

            let prefix = format!("{}-{column}", kind.as_str());
            let effective = prepared.resolved_style();
            write!(
                svg,
                r#"<g transform="translate({x} {y})"><title>{kind:?}, {:?}, {:?}, {:?}, {:?}"#,
                effective.background(),
                effective.shape(),
                effective.palette(),
                effective.expression()
            )?;
            for item in effective.accessories().iter() {
                write!(svg, ", {item:?}")?;
            }
            svg.push_str("</title>");
            prepared.write_svg(&mut svg, SvgOptions::fragment(&prefix)?)?;
            svg.push_str("</g>");
        }
    }
    svg.push_str("</svg>");
    Ok((sheet.into_ppm(), svg))
}
