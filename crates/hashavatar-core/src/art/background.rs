use super::util::{Canvas, role_color, themed_color};
use crate::{
    AvatarBackground, AvatarError, AvatarPalette, AvatarShape, AvatarTraitVector, ResolvedStyle,
    fixed::Fixed,
    geometry::Point,
    paint::{Color, Paint},
    scene::{Command, SceneSink, Stroke},
};

pub(super) fn compile(
    scene: &mut dyn SceneSink,
    style: ResolvedStyle,
    traits: AvatarTraitVector,
) -> Result<(), AvatarError> {
    let canvas = Canvas::new(scene)?;
    // The circular clip follows the short side. Distribute the entire
    // pattern within that square, not across the transparent margins.
    let canvas = if style.shape() == AvatarShape::Circle {
        canvas.centered_square()?
    } else {
        canvas
    };
    match style.background() {
        AvatarBackground::Transparent => Ok(()),
        AvatarBackground::Themed => {
            let roles = style.color_roles();
            let white = Color::rgb(255, 255, 255);
            let primary = role_color(roles.primary());
            let (top, bottom) = if style.palette() == AvatarPalette::Default {
                let tint = pastel(traits.accent_hue()).mix(primary, 26);
                (white.mix(tint, 48), tint)
            } else {
                (
                    white.mix(role_color(roles.accent()), 32),
                    white.mix(primary, 92),
                )
            };
            push_gradient(scene, canvas, top, bottom)
        }
        AvatarBackground::Sunrise => push_gradient(
            scene,
            canvas,
            Color::rgb(255, 247, 212),
            Color::rgb(255, 154, 92),
        ),
        AvatarBackground::Ocean => push_gradient(
            scene,
            canvas,
            Color::rgb(214, 248, 252),
            Color::rgb(42, 126, 176),
        ),
        AvatarBackground::White => push_solid(scene, canvas, Color::rgb(255, 255, 255)),
        AvatarBackground::Black => push_solid(scene, canvas, Color::rgb(0, 0, 0)),
        AvatarBackground::Dark => push_solid(scene, canvas, Color::rgb(28, 32, 39)),
        AvatarBackground::Light => push_solid(scene, canvas, Color::rgb(247, 249, 246)),
        AvatarBackground::PolkaDot => push_polka(scene, canvas, traits),
        AvatarBackground::Striped => push_stripes(scene, canvas, traits),
        AvatarBackground::Checkerboard => push_checkerboard(scene, canvas),
        AvatarBackground::Grid => push_grid(scene, canvas),
        AvatarBackground::Starry => push_stars(scene, canvas, traits.pattern_seed()),
    }
}

fn pastel(sample: u16) -> Color {
    match sample >> 13 {
        0 => Color::rgb(174, 218, 251),
        1 => Color::rgb(158, 234, 205),
        2 => Color::rgb(253, 204, 167),
        3 => Color::rgb(209, 195, 249),
        4 => Color::rgb(254, 192, 209),
        5 => Color::rgb(251, 224, 153),
        6 => Color::rgb(165, 230, 239),
        _ => Color::rgb(209, 237, 170),
    }
}

fn push_solid(scene: &mut dyn SceneSink, canvas: Canvas, color: Color) -> Result<(), AvatarError> {
    scene.push(Command::Rect {
        rect: canvas.bounds,
        paint: Paint::solid(color),
    })
}

fn push_gradient(
    scene: &mut dyn SceneSink,
    canvas: Canvas,
    top: Color,
    bottom: Color,
) -> Result<(), AvatarError> {
    scene.push(Command::Rect {
        rect: canvas.bounds,
        paint: Paint::LinearGradient {
            start: Point::new(canvas.bounds.left, canvas.bounds.top),
            end: Point::new(canvas.bounds.left, canvas.bounds.bottom),
            start_color: top,
            end_color: bottom,
        },
    })
}

fn push_polka(
    scene: &mut dyn SceneSink,
    canvas: Canvas,
    traits: AvatarTraitVector,
) -> Result<(), AvatarError> {
    push_solid(scene, canvas, Color::rgb(248, 250, 247))?;
    let dot = themed_color(traits.accent_hue(), 80, 210, 5).with_opacity(82);
    for row in 0_i32..4 {
        for column in 0_i32..3 {
            scene.push(Command::Ellipse {
                center: Point::new(
                    canvas.x(column * 32 + 11 + (row % 2) * 14)?,
                    canvas.y(row * 25 + 12)?,
                ),
                radius_x: canvas.s(2)?,
                radius_y: canvas.s(2)?,
                paint: Paint::solid(dot),
            })?;
        }
    }
    Ok(())
}

fn push_stripes(
    scene: &mut dyn SceneSink,
    canvas: Canvas,
    traits: AvatarTraitVector,
) -> Result<(), AvatarError> {
    push_solid(scene, canvas, Color::rgb(248, 250, 247))?;
    let stroke = Stroke {
        width: canvas.s(6)?,
        paint: Paint::solid(themed_color(traits.accent_hue(), 90, 190, 9).with_opacity(58)),
    };
    for index in -2_i32..6 {
        scene.push(Command::Line {
            start: Point::new(canvas.x(index * 20)?, canvas.bounds.top),
            end: Point::new(canvas.x(index * 20 + 55)?, canvas.bounds.bottom),
            stroke,
        })?;
    }
    Ok(())
}

fn push_checkerboard(scene: &mut dyn SceneSink, canvas: Canvas) -> Result<(), AvatarError> {
    push_solid(scene, canvas, Color::rgb(248, 250, 247))?;
    for row in 0_i32..5 {
        for column in 0_i32..5 {
            if (row + column) % 2 == 1 {
                scene.push(Command::Rect {
                    rect: crate::geometry::Rect::new(
                        canvas.x(column * 20)?,
                        canvas.y(row * 20)?,
                        canvas.x((column + 1) * 20)?,
                        canvas.y((row + 1) * 20)?,
                    ),
                    paint: Paint::solid(Color::rgb(226, 232, 226)),
                })?;
            }
        }
    }
    Ok(())
}

fn push_grid(scene: &mut dyn SceneSink, canvas: Canvas) -> Result<(), AvatarError> {
    push_solid(scene, canvas, Color::rgb(248, 250, 247))?;
    let stroke = Stroke {
        width: canvas.s(1)?.max(Fixed::from_integer(1)?),
        paint: Paint::solid(Color::rgb(214, 222, 216)),
    };
    for index in 1_i32..5 {
        let x = canvas.x(index * 20)?;
        let y = canvas.y(index * 20)?;
        scene.push(Command::Line {
            start: Point::new(x, canvas.bounds.top),
            end: Point::new(x, canvas.bounds.bottom),
            stroke,
        })?;
        scene.push(Command::Line {
            start: Point::new(canvas.bounds.left, y),
            end: Point::new(canvas.bounds.right, y),
            stroke,
        })?;
    }
    Ok(())
}

fn push_stars(scene: &mut dyn SceneSink, canvas: Canvas, seed: u16) -> Result<(), AvatarError> {
    push_solid(scene, canvas, Color::rgb(17, 24, 39))?;
    let mut state = u32::from(seed) ^ 0x9e37_79b9;
    // Jitter half the stars in the margins shared by all frame shapes.
    // Purely random points can all land behind the subject or outside the clip.
    let margins = [(9, 33), (25, 18), (68, 17), (84, 51), (63, 78), (15, 68)];
    let mut sample = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        i32::try_from(state >> 8).map_err(|_| AvatarError::NumericRange)
    };
    for index in 0..12 {
        let (x, y) = match margins.get(index) {
            Some(&(left, top)) => (left + sample()? % 7, top + sample()? % 7),
            None => (5 + sample()? % 91, 5 + sample()? % 91),
        };
        let radius = if index % 5 == 0 {
            canvas.s(2)?
        } else {
            canvas.s(1)?.max(Fixed::from_ratio(3, 4)?)
        };
        scene.push(Command::Ellipse {
            center: Point::new(canvas.x(x)?, canvas.y(y)?),
            radius_x: radius,
            radius_y: radius,
            paint: Paint::solid(Color::rgba(255, 255, 255, 190)),
        })?;
    }
    Ok(())
}
