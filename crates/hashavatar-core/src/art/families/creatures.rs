use super::{Brush, Draw, Face, Rig};
use crate::{AvatarError, AvatarKind, paint::Color};

pub(super) fn compile(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    match rig.style.kind() {
        AvatarKind::Ghost => ghost(brush, rig, face),
        AvatarKind::Slime => slime(brush, rig, face),
        AvatarKind::Bird => bird(brush, rig, face),
        AvatarKind::Octopus => octopus(brush, rig, face),
        AvatarKind::Penguin => penguin(brush, rig, face),
        _ => Err(AvatarError::InvalidScene),
    }
}

fn ghost(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let edge = rig.primary.mix(rig.ink, 97);
    let wave = 71 + i32::from(rig.traits.detail_a() % 6);
    for side in [-1, 1] {
        let start = (50 + side * 21, 61);
        let end = (50 + side * 32, 54);
        brush.line(start, end, 12, edge)?;
        brush.line(start, end, 8, rig.primary)?;
    }
    brush.dot((50, 46), 26, edge)?;
    brush.rect((24, 46), (76, 76), edge)?;
    brush.dot((50, 46), 24, rig.primary)?;
    brush.rect((26, 46), (74, 76), rig.primary)?;
    for x in [33, 50, 67] {
        let y = if x == 50 { 77 } else { wave };
        brush.dot((x, y), 9, edge)?;
        brush.oval((x, y - 2), 8, 9, rig.primary)?;
    }
    brush.rect((26, 61), (74, 72), rig.primary)?;
    for x in [33, 67] {
        brush.oval((x, 57), 4, 2, Color::rgb(248, 154, 168))?;
    }
    if rig.native_mouth() {
        brush.oval((50, face.mouth), 4, 6, rig.ink)?;
    }
    Ok(())
}

fn slime(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let drop = 76 + i32::from(rig.traits.proportion_b() % 6);
    for (x, y) in [(27, 73), (40, drop), (58, 76), (72, 78)] {
        brush.line((x, 60), (x, y), 12, rig.shade())?;
        brush.line((x, 60), (x, y - 2), 12, rig.primary)?;
    }
    brush.oval((50, 55), 30, 25, rig.primary)?;
    brush.oval((41, 38), 8, 4, rig.tint())?;
    for (x, y, radius) in [(27, 58, 2), (69, 42, 3), (73, 47, 1), (64, 69, 2)] {
        brush.dot((x, y), radius, rig.secondary.mix(rig.light, 120))?;
    }
    if rig.native_mouth() {
        brush.curve(
            (42, face.mouth - 2),
            (50, face.mouth + 6),
            (58, face.mouth - 2),
            2,
            rig.ink,
        )?;
    }
    Ok(())
}

fn bird(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    if !rig.headwear() && !rig.has(crate::AvatarAccessory::Halo) {
        let crest = 17 + i32::from(rig.traits.detail_a() % 5);
        brush.line((49, 31), (44, crest), 6, rig.secondary)?;
        brush.line((52, 31), (56, crest + 2), 6, rig.secondary)?;
    }
    for x in [38, 62] {
        brush.oval((x, 81), 7, 4, rig.accent)?;
    }
    brush.oval((50, 54), 28, 29, rig.primary)?;
    brush.oval((50, 65), 19, 16, rig.tint())?;
    for side in [-1, 1] {
        brush.oval((50 + side * 24, 60), 8, 15, rig.secondary)?;
        brush.oval((face.eye_x(side), face.eyes), 9, 10, rig.light)?;
    }
    beak(brush, rig, face)
}

fn penguin(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let coat = rig.primary.mix(rig.ink, 81);
    let light = rig.light.mix(rig.secondary, 32);
    let outline = coat.mix(light, 92);
    let width = 24 + i32::from(rig.traits.proportion_a() % 3);
    for side in [-1, 1] {
        brush.oval((50 + side * 12, 85), 9, 4, rig.accent)?;
        let shoulder = (50 + side * 20, 52);
        let tip = (50 + side * 29, 68);
        brush.line(shoulder, tip, 13, outline)?;
        brush.line(shoulder, tip, 10, coat)?;
    }
    brush.oval((50, 53), width + 2, 35, outline)?;
    brush.oval((50, 53), width, 33, coat)?;
    brush.oval((50, 66), 19, 18, light)?;
    for side in [-1, 1] {
        brush.oval((face.eye_x(side), face.eyes + 3), 11, 15, light)?;
    }
    beak(brush, rig, face)
}

fn beak(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let orange = Color::rgb(248, 157, 41).mix(rig.accent, 47);
    if rig.native_mouth() {
        brush.tri(
            (42, face.mouth - 3),
            (58, face.mouth - 3),
            (50, face.mouth + 6),
            orange,
        )?;
        brush.tri(
            (42, face.mouth - 3),
            (58, face.mouth - 3),
            (50, face.mouth - 7),
            orange.mix(rig.light, 70),
        )
    } else {
        // The expression is drawn inside the bill, not as a second mouth.
        brush.tri(
            (37, face.mouth),
            (63, face.mouth),
            (50, face.mouth + 9),
            orange,
        )?;
        brush.tri(
            (37, face.mouth),
            (63, face.mouth),
            (50, face.mouth - 7),
            orange.mix(rig.light, 65),
        )
    }
}

fn octopus(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let curl = 76 + i32::from(rig.traits.detail_b() % 5);
    for side in [-1, 1] {
        let x = |amount| 50 + amount * side;
        for (start, end, y) in [(22, 35, 69), (16, 25, 76), (12, 15, curl + 2), (5, 5, 84)] {
            brush.line((x(start), 61), (x(end), y), 8, rig.primary)?;
            brush.dot((x(end), y), 2, rig.tint())?;
        }
    }
    brush.oval((50, 48), 28, 26, rig.primary)?;
    brush.oval((41, 31), 6, 3, rig.tint())?;
    if rig.native_mouth() {
        brush.oval((50, face.mouth), 6, 5, rig.secondary)?;
        brush.dot((50, face.mouth), 3, rig.ink)?;
    }
    Ok(())
}
