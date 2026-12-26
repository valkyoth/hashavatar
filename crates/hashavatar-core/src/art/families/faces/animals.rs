mod domestic;
mod fantasy;
mod wild;

use super::{Brush, Draw, Face, Rig};
use crate::{AvatarError, AvatarKind, paint::Color};

pub(super) fn compile(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    match rig.style.kind() {
        AvatarKind::Cat => domestic::cat(brush, rig, face),
        AvatarKind::Dog => domestic::dog(brush, rig, face),
        AvatarKind::Fox => wild::fox(brush, rig, face),
        AvatarKind::Bear => wild::bear(brush, rig, face),
        AvatarKind::Panda => wild::panda(brush, rig, face),
        AvatarKind::Frog => fantasy::frog(brush, rig, face),
        AvatarKind::Dragon => fantasy::dragon(brush, rig, face),
        _ => Err(AvatarError::InvalidScene),
    }
}

fn head(brush: &mut Brush<'_>, rig: Rig, color: Color) -> Draw {
    let width = 29 + i32::from(rig.traits.proportion_a() % 4);
    let height = 26 + i32::from(rig.traits.proportion_b() % 3);
    brush.oval((50, 54), width, height, color)
}

fn muzzle(brush: &mut Brush<'_>, rig: Rig, face: Face, nose: Color) -> Draw {
    let y = face.mouth;
    let nose_y = if rig.native_mouth() { y - 7 } else { y - 9 };
    brush.oval((50, nose_y), 5, 3, nose)?;
    brush.tri((46, nose_y + 1), (54, nose_y + 1), (50, nose_y + 4), nose)?;
    if rig.native_mouth() {
        brush.line((50, y - 3), (50, y), 2, rig.ink)?;
        brush.curves(
            (43, y),
            &[((46, y + 5), (50, y)), ((54, y + 5), (57, y))],
            2,
            rig.ink,
        )?;
    }
    Ok(())
}
