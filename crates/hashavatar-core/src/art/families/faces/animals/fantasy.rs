use super::{Brush, Color, Draw, Face, Rig, head};
use crate::AvatarAccessory;

pub(super) fn frog(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let width = 29 + i32::from(rig.traits.proportion_a() % 4);
    if rig.headwear() {
        brush.oval((50, 40), 20, 13, rig.primary)?;
    }
    brush.oval((50, 58), width, 22, rig.primary)?;
    brush.oval((50, 67), width - 9, 12, rig.tint())?;
    for side in [-1, 1] {
        let x = face.eye_x(side);
        brush.dot((x, face.eyes), 13, rig.primary)?;
        brush.dot((x, face.eyes), 9, rig.light)?;
        brush.dot((50 + side * 4, 54), 1, rig.ink)?;
        brush.oval(
            (50 + side * 21, 60),
            5,
            3,
            Color::rgb(248, 140, 136).mix(rig.accent, 55),
        )?;
    }
    if rig.native_mouth() {
        brush.curve(
            (36, face.mouth),
            (50, face.mouth + 12),
            (64, face.mouth),
            2,
            rig.ink,
        )?;
    }
    Ok(())
}

pub(super) fn dragon(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let horn = rig.accent.mix(rig.light, 88);
    let tip = 16 + i32::from(rig.traits.detail_b() % 4);
    for side in [-1, 1] {
        let x = |amount| 50 + side * amount;
        if !rig.has(AvatarAccessory::Horns) {
            brush.tri((x(8), 34), (x(26), tip), (x(22), 43), horn)?;
        }
        brush.tri((x(22), 47), (x(39), 38), (x(28), 60), rig.shade())?;
        brush.tri((x(22), 51), (x(39), 54), (x(22), 65), rig.shade())?;
    }
    if !rig.headwear() && !rig.has(AvatarAccessory::Halo) {
        for x in [42, 50, 58] {
            brush.tri(
                (x - 6, 32),
                (x, if x == 50 { 18 } else { 23 }),
                (x + 6, 32),
                rig.accent,
            )?;
        }
    }
    head(brush, rig, rig.primary)?;
    brush.oval((50, 66), 21, 14, rig.secondary.mix(rig.light, 35))?;
    for side in [-1, 1] {
        brush.oval((50 + side * 6, 61), 2, 3, rig.ink)?;
    }
    if rig.native_mouth() {
        brush.curve(
            (36, face.mouth),
            (50, face.mouth + 8),
            (64, face.mouth),
            2,
            rig.ink,
        )?;
        for side in [-1, 1] {
            let x = 50 + side * 10;
            brush.tri((x - 3, 70), (x + 3, 70), (x, 76), rig.light)?;
        }
    }
    Ok(())
}
