use super::{Brush, Color, Draw, Face, Rig, head, muzzle};
use crate::AvatarAccessory;

pub(super) fn cat(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let pink = Color::rgb(242, 141, 146).mix(rig.accent, 54);
    let tip = 17 + i32::from(rig.traits.detail_a() % 5);
    let ear = if rig.has(AvatarAccessory::Horns) {
        21
    } else {
        28
    };
    for side in [-1, 1] {
        let x = |amount| 50 + side * amount;
        brush.tri((x(ear + 2), 51), (x(ear), tip), (x(4), 35), rig.primary)?;
        brush.tri((x(ear - 2), 43), (x(ear - 3), tip + 7), (x(10), 36), pink)?;
    }
    head(brush, rig, rig.primary)?;
    let stripe = rig.shade();
    let length = 37 + i32::from(rig.traits.detail_b() % 5);
    brush.tri((47, 28), (53, 28), (50, length), stripe)?;
    for side in [-1, 1] {
        let x = |amount| 50 + side * amount;
        brush.tri((x(7), 29), (x(13), 30), (x(8), length - 3), stripe)?;
        brush.oval((x(6), 65), 10, 8, rig.secondary.mix(rig.light, 150))?;
        for (start, end) in [(60, 57), (64, 67)] {
            brush.line((x(16), start), (x(35), end), 1, rig.ink)?;
        }
    }
    muzzle(brush, rig, face, pink.mix(rig.ink, 45))
}

pub(super) fn dog(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let length = 56 + i32::from(rig.traits.detail_b() % 8);
    let ear = rig.secondary.mix(rig.ink, 94);
    let root = if rig.has(AvatarAccessory::Horns) {
        17
    } else {
        22
    };
    head(brush, rig, rig.primary)?;
    for side in [-1, 1] {
        brush.line((50 + side * root, 33), (50 + side * 32, length), 16, ear)?;
        brush.oval((50 + side * 30, length), 9, 10, ear)?;
    }
    let side = if rig.traits.detail_a() % 2 == 0 {
        -1
    } else {
        1
    };
    brush.oval((face.eye_x(side), face.eyes), 10, 11, rig.tint())?;
    brush.oval((50, 65), 16, 12, rig.light)?;
    if rig.native_mouth() && !rig.has(AvatarAccessory::Bowtie) && !rig.has(AvatarAccessory::Scarf) {
        brush.oval((50, 74), 5, 7, Color::rgb(235, 117, 132))?;
        brush.line((50, 72), (50, 76), 1, Color::rgb(187, 72, 97))?;
    }
    muzzle(brush, rig, face, rig.ink)
}
