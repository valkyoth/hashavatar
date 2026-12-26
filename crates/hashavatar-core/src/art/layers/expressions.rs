use super::{Brush, Draw, Face, Rig};
use crate::{AvatarAccessory, AvatarExpression as Expression, AvatarKind, paint::Color};

pub(super) fn compile(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let expression = rig.style.expression();
    let patch = rig.has(AvatarAccessory::Eyepatch);
    if expression == Expression::Cool {
        shades(brush, rig, face)?;
    } else {
        for side in [-1, 1] {
            if patch && side == -1 {
                continue;
            }
            eye(brush, rig, face, side, patch)?;
        }
    }
    let y = face.mouth;
    let color = if matches!(rig.style.kind(), AvatarKind::Ninja | AvatarKind::Astronaut) {
        rig.light
    } else {
        rig.ink
    };
    match expression {
        Expression::Default | Expression::Cool => Ok(()),
        Expression::Sleepy => brush.oval((50, y), 3, 2, color),
        Expression::Winking => brush.curve((43, y), (50, y + 6), (58, y - 2), 2, color),
        Expression::Happy => {
            brush.silhouette(
                (41, y - 2),
                &[
                    ((50, y + 1), (59, y - 2)),
                    ((57, y + 5), (50, y + 5)),
                    ((43, y + 5), (41, y - 2)),
                ],
                color,
            )?;
            brush.oval((50, y + 3), 4, 2, Color::rgb(245, 121, 134))
        }
        Expression::Grumpy => brush.curve((43, y + 3), (50, y - 4), (57, y + 3), 2, color),
        Expression::Surprised => {
            brush.oval((50, y + 1), 4, 5, color)?;
            brush.oval((50, y + 3), 2, 1, Color::rgb(237, 130, 133))
        }
        Expression::Crying => {
            brush.curve((42, y + 3), (50, y - 5), (58, y + 3), 2, color)?;
            let x = face.eye_x(1) + 3;
            let y = face.eyes + face.lens() + 4;
            let blue = Color::rgb(59, 173, 246);
            brush.tri((x, y - 7), (x - 3, y), (x + 3, y), blue)?;
            brush.dot((x, y), 3, blue)?;
            brush.dot((x + 1, y - 1), 1, rig.light)
        }
    }
}

fn eye(brush: &mut Brush<'_>, rig: Rig, face: Face, side: i32, patch: bool) -> Draw {
    let x = face.eye_x(side);
    let y = face.eyes;
    let expression = rig.style.expression();
    let visor = matches!(
        rig.style.kind(),
        AvatarKind::Robot | AvatarKind::Knight | AvatarKind::Astronaut
    );
    let contrast = if visor || matches!(rig.style.kind(), AvatarKind::Panda) {
        rig.light
    } else {
        rig.ink
    };
    match expression {
        Expression::Sleepy => {
            return brush.curve((x - 5, y - 1), (x, y + 4), (x + 5, y - 1), 2, contrast);
        }
        Expression::Winking if side == -1 || patch => {
            return brush.curve((x - 5, y + 1), (x, y - 5), (x + 5, y + 1), 2, contrast);
        }
        Expression::Surprised => {
            brush.dot((x, y), face.radius + 1, rig.light)?;
            return brush.dot((x, y), 3, rig.ink);
        }
        _ => {}
    }
    if expression == Expression::Grumpy && !visor {
        brush.dot((x, y), face.radius, rig.light)?;
        brush.dot((x, y + 1), face.radius - 1, rig.ink)?;
    } else if visor {
        let color = if rig.style.kind() == AvatarKind::Robot {
            rig.accent.mix(rig.light, 120)
        } else {
            rig.light
        };
        brush.oval((x, y), face.radius, face.radius + 1, color)?;
        brush.oval((x, y), 2, 3, rig.ink)?;
    } else if rig.style.kind() == AvatarKind::Panda {
        brush.dot((x, y), face.radius + 1, rig.light)?;
        brush.dot((x, y), 3, rig.ink)?;
        brush.dot((x - 1, y - 1), 1, rig.light)?;
    } else {
        let radius = face.radius;
        if matches!(rig.style.kind(), AvatarKind::Cat | AvatarKind::Dragon) {
            brush.oval((x, y), radius + 1, radius + 1, Color::rgb(246, 209, 98))?;
            brush.oval((x, y), 3, radius + 1, rig.ink)?;
        } else {
            let tall = if rig.style.kind() == AvatarKind::Alien {
                2
            } else {
                1
            };
            brush.oval((x, y), radius, radius + tall, rig.ink)?;
        }
        brush.dot((x - 1, y - 2), if radius >= 5 { 2 } else { 1 }, rig.light)?;
    }
    if matches!(expression, Expression::Grumpy | Expression::Crying) {
        let tilt = if expression == Expression::Grumpy {
            1
        } else {
            -1
        };
        let brow = y - face.radius + 1;
        brush.line(
            (x + side * 5, brow - 2 * tilt),
            (x - side * 5, brow + 2 * tilt),
            2,
            contrast,
        )?;
    }
    Ok(())
}

fn shades(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let y = face.eyes;
    let width = face.lens();
    let lens = if rig.style.kind() == AvatarKind::Knight {
        Color::rgb(44, 91, 126)
    } else {
        rig.ink
    };
    let rim = lens.mix(rig.light, 92);
    for side in [-1, 1] {
        let x = face.eye_x(side);
        brush.oval((x, y), width, 7, lens)?;
        brush.rect((x - width, y - 5), (x + width, y), lens)?;
        brush.line((x - 3, y + 2), (x + 1, y - 2), 2, rim)?;
    }
    let half = face.spacing + width + 1;
    brush.line((50 - half, y - 5), (50 + half, y - 5), 2, rim)?;
    brush.line((48, y - 2), (52, y - 2), 2, lens)
}
