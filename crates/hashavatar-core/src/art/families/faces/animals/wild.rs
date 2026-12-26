use super::{Brush, Draw, Face, Rig, head, muzzle};
use crate::AvatarAccessory;

pub(super) fn fox(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let cream = rig.secondary.mix(rig.light, 178);
    // At x=20 the sloping hexagon edge crosses y=17.68.
    let tip = 19 + i32::from(rig.traits.detail_a() % 4);
    let ear = if rig.has(AvatarAccessory::Horns) {
        23
    } else {
        30
    };
    for side in [-1, 1] {
        let x = |amount| 50 + side * amount;
        brush.tri((x(ear), tip), (x(3), 34), (x(ear - 2), 49), rig.ink)?;
        brush.tri(
            (x(ear - 3), tip + 6),
            (x(4), 35),
            (x(ear - 4), 47),
            rig.primary,
        )?;
        brush.tri((x(ear - 6), tip + 11), (x(10), 36), (x(ear - 6), 43), cream)?;
    }
    let width = 28 + i32::from(rig.traits.proportion_a() % 3);
    brush.oval((50, 50), width, 22, rig.primary)?;
    // Swept cheek tufts meet at the tapered chin, clear of the eyes.
    let point = 32 + i32::from(rig.traits.detail_b() % 5);
    for side in [-1, 1] {
        let x = |amount| 50 + side * amount;
        brush.tri((x(point), 57), (x(24), 39), (x(6), 69), rig.primary)?;
        brush.tri((x(point), 57), (50, 60), (50, 79), cream)?;
    }
    brush.oval((50, 67), 14, 11, cream)?;
    muzzle(brush, rig, face, rig.ink)
}

pub(super) fn panda(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let dark = rig.primary.mix(rig.ink, 106);
    let white = rig.light.mix(rig.secondary, 32);
    let y = 31 + i32::from(rig.traits.detail_b() % 4);
    let (spacing, radius) = if rig.has(AvatarAccessory::Horns) {
        (18, 9)
    } else {
        (23, 12)
    };
    for side in [-1, 1] {
        brush.dot((50 + side * spacing, y), radius, dark)?;
    }
    head(brush, rig, rig.secondary.mix(rig.ink, 43))?;
    brush.oval((50, 54), 28, 26, white)?;
    for side in [-1, 1] {
        let x = face.eye_x(side);
        brush.line(
            (x - side, face.eyes - 2),
            (x + side * 2, face.eyes + 3),
            15,
            dark,
        )?;
    }
    muzzle(brush, rig, face, rig.ink)
}

pub(super) fn bear(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let y = 29 + i32::from(rig.traits.detail_a() % 3);
    let inner = rig.secondary.mix(rig.accent, 92);
    let (spacing, radius) = if rig.has(AvatarAccessory::Horns) {
        (17, 9)
    } else {
        (22, 12)
    };
    for side in [-1, 1] {
        let x = 50 + side * spacing;
        brush.dot((x, y), radius, rig.primary)?;
        brush.dot((x, y), radius - 4, inner)?;
    }
    head(brush, rig, rig.primary)?;
    brush.oval((50, 65), 15, 12, rig.secondary.mix(rig.light, 62))?;
    muzzle(brush, rig, face, rig.ink)
}
