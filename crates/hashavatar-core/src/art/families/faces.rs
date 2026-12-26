mod animals;
mod characters;

use super::{Brush, Draw, Face, Rig};
use crate::{AvatarAccessory, AvatarKind, paint::Color};

pub(super) fn compile(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    match rig.style.kind() {
        AvatarKind::Robot => robot(brush, rig, face),
        AvatarKind::Alien => alien(brush, rig, face),
        AvatarKind::Monster => monster(brush, rig, face),
        AvatarKind::Skull => skull(brush, rig, face),
        AvatarKind::Wizard => characters::wizard(brush, rig, face),
        AvatarKind::Knight => characters::knight(brush, rig, face),
        AvatarKind::Ninja => characters::ninja(brush, rig, face),
        AvatarKind::Astronaut => characters::astronaut(brush, rig, face),
        _ => animals::compile(brush, rig, face),
    }
}

fn robot(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let metal = rig.secondary.mix(rig.ink, 100);
    if !rig.headwear() && !rig.has(AvatarAccessory::Halo) && !rig.has(AvatarAccessory::Headphones) {
        let x = 45 + i32::from(rig.traits.detail_a() % 11);
        brush.line((50, 30), (x, 16), 3, metal)?;
        brush.dot((x, 16), 5, rig.accent)?;
        brush.dot((x - 1, 15), 2, rig.light)?;
    }
    for x in [20, 80] {
        brush.line((x, 44), (x, 57), 8, metal)?;
        brush.line((x, 47), (x, 53), 3, rig.accent)?;
    }
    brush.rect((21, 33), (79, 74), rig.primary)?;
    brush.line((27, 33), (73, 33), 12, rig.primary)?;
    brush.line((27, 73), (73, 73), 12, rig.primary)?;
    brush.line((36, face.eyes), (64, face.eyes), 22, metal)?;
    if rig.native_mouth() {
        brush.line((39, face.mouth), (61, face.mouth), 8, rig.ink)?;
        for x in [41, 47, 53, 59] {
            brush.line(
                (x, face.mouth - 2),
                (x, face.mouth + 2),
                2,
                rig.accent.mix(rig.light, 80),
            )?;
        }
    }
    Ok(())
}

fn alien(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let width = 26 + i32::from(rig.traits.proportion_a() % 4);
    brush.oval((50, 45), width, 25, rig.primary)?;
    brush.oval((50, 54), 23, 26, rig.primary)?;
    brush.oval((41, 29), 6, 3, rig.tint())?;
    for side in [-1, 1] {
        brush.dot((50 + side * 3, 60), 1, rig.shade())?;
        brush.dot((50 + side * 17, 58), 2, rig.accent)?;
    }
    if rig.native_mouth() {
        brush.line((45, face.mouth), (55, face.mouth), 2, rig.ink)?;
    }
    Ok(())
}

fn monster(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let markings = rig.shade().mix(rig.secondary, 56);
    if !rig.headwear() {
        for side in [-1, 1] {
            let x = 50 + side * 18;
            brush.tri((x - 8, 36), (x + side * 4, 17), (x + 8, 36), markings)?;
        }
    }
    for x in [34, 50, 66] {
        let y = if x == 50 { 86 } else { 83 };
        brush.line((x, 70), (x, y), 9, markings)?;
    }
    let width = 27 + i32::from(rig.traits.proportion_a() % 4);
    brush.oval((50, 54), width, 28, rig.primary)?;
    for (x, y, size) in [(31, 59, 3), (53, 36, 3), (69, 61, 2)] {
        brush.dot((x, y), size, rig.shade())?;
    }
    for side in [-1, 1] {
        brush.dot((face.eye_x(side), face.eyes), 8, rig.light)?;
    }
    if rig.native_mouth() {
        brush.oval((50, face.mouth), 15, 8, rig.ink)?;
        for x in [43, 57] {
            brush.tri((x - 3, 61), (x + 3, 61), (x, 68), rig.light)?;
        }
        brush.oval((50, 72), 6, 2, Color::rgb(231, 110, 125))?;
    }
    Ok(())
}

fn skull(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let width = 27 + i32::from(rig.traits.proportion_a() % 3);
    brush.oval((50, 47), width + 1, 27, rig.shade())?;
    brush.rect((32, 57), (68, 80), rig.shade())?;
    brush.oval((50, 47), width, 25, rig.primary)?;
    brush.rect((34, 58), (66, 78), rig.primary)?;
    if !rig.headwear() {
        let x = 42 + i32::from(rig.traits.detail_b() % 5);
        brush.line((x, 24), (x + 5, 30), 1, rig.shade())?;
        brush.line((x + 5, 30), (x + 2, 35), 1, rig.shade())?;
    }
    brush.tri((50, 55), (46, 62), (54, 62), rig.ink)?;
    if rig.native_mouth() {
        brush.line((38, face.mouth), (62, face.mouth), 2, rig.ink)?;
        for x in [43, 50, 57] {
            brush.line((x, 66), (x, 74), 2, rig.ink)?;
        }
    }
    Ok(())
}
