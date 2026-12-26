use super::{Brush, Draw, Face, Rig};
use crate::{AvatarAccessory, AvatarKind, AvatarPalette, paint::Color};

// Keep small details readable against dark visors, hoods and backgrounds,
// including when the caller composites a transparent avatar elsewhere.
fn trim(rig: Rig) -> Color {
    match rig.style.palette() {
        AvatarPalette::DeepSeaBlue | AvatarPalette::Crimson => rig.accent.mix(rig.light, 120),
        _ => rig.accent,
    }
}

pub(super) fn compile(
    brush: &mut Brush<'_>,
    rig: Rig,
    face: Face,
    item: AvatarAccessory,
    offset: i32,
) -> Draw {
    match item {
        AvatarAccessory::Glasses => glasses(brush, rig, face),
        AvatarAccessory::Hat => hat(brush, rig, face, face.brim + offset),
        AvatarAccessory::Headphones => headphones(brush, rig, face, face.eyes + offset),
        AvatarAccessory::Crown => crown(brush, rig, face, face.brim + offset),
        AvatarAccessory::Bowtie => bowtie(brush, rig, face.neck),
        AvatarAccessory::Eyepatch => eyepatch(brush, rig, face),
        AvatarAccessory::Scarf => scarf(brush, rig, face),
        AvatarAccessory::Halo => halo(brush, rig, face.brim - 16 + offset),
        AvatarAccessory::Horns => horns(brush, rig, face.brim + offset),
    }
}

fn glasses(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let radius = face.lens();
    let y = face.eyes;
    let rim = match rig.style.kind() {
        AvatarKind::Robot | AvatarKind::Astronaut => rig.light,
        AvatarKind::Panda => match rig.style.palette() {
            AvatarPalette::NeonMint | AvatarPalette::PastelPink | AvatarPalette::Gold => rig.ink,
            _ => trim(rig),
        },
        AvatarKind::Knight => trim(rig),
        _ => rig.ink,
    };
    for side in [-1, 1] {
        let x = face.eye_x(side);
        brush.ring((x, y), radius, radius, 2, rim)?;
        brush.line(
            (x + side * radius, y - 1),
            (50 + side * (face.half - 4), y - 3),
            2,
            rim,
        )?;
    }
    let gap = face.spacing - radius;
    brush.line((50 - gap, y - 1), (50 + gap, y - 1), 2, rim)
}

fn hat(brush: &mut Brush<'_>, rig: Rig, face: Face, y: i32) -> Draw {
    let half = face.half * 3 / 4;
    let top = (y - 15).max(if rig.has(AvatarAccessory::Halo) {
        20
    } else {
        12
    });
    let felt = rig.ink.mix(rig.light, 54);
    brush.rect((35, top), (65, y), felt)?;
    brush.oval((50, top), 15, 2, rig.ink.mix(rig.light, 92))?;
    brush.rect(
        (35, (y - 7).max(top + 1)),
        (65, y - 2),
        trim(rig).mix(rig.light, 45),
    )?;
    brush.line((50 - half, y), (50 + half, y), 4, felt)
}

fn headphones(brush: &mut Brush<'_>, rig: Rig, face: Face, y: i32) -> Draw {
    // When worn together, the band disappears under the brim, not across it.
    let brim = rig.has(AvatarAccessory::Hat)
        || rig.has(AvatarAccessory::Crown)
        || (rig.style.kind() == AvatarKind::Wizard && !rig.headwear());
    let band = rig.ink.mix(rig.light, 68);
    if brim {
        for side in [-1, 1] {
            brush.line(
                (50 + side * face.half, y),
                (50 + side * (face.half * 3 / 4 - 1), face.brim),
                3,
                band,
            )?;
        }
    } else {
        brush.arch(
            (50 - face.half, y),
            (50 + face.half, y),
            face.brim - 9,
            3,
            band,
        )?;
    }
    for side in [-1, 1] {
        let x = 50 + side * face.half;
        brush.line((x, y - 5), (x, y + 6), 13, rig.ink)?;
        brush.line((x + side * 2, y - 5), (x + side * 2, y + 6), 8, trim(rig))?;
    }
    Ok(())
}

fn crown(brush: &mut Brush<'_>, rig: Rig, face: Face, y: i32) -> Draw {
    let gold = Color::rgb(254, 192, 52).mix(rig.accent, 38);
    let half = face.half * 3 / 4;
    let peak = (y - 16).max(if rig.has(AvatarAccessory::Halo) {
        19
    } else {
        12
    });
    brush.polygon(
        &[
            (50 - half + 3, y),
            (50 - half, peak + 3),
            (41, y - 6),
            (50, peak),
            (59, y - 6),
            (50 + half, peak + 3),
            (50 + half - 3, y),
        ],
        gold,
    )?;
    brush.line(
        (50 - half + 3, y),
        (50 + half - 3, y),
        4,
        Color::rgb(202, 119, 32),
    )?;
    brush.oval((50, y - 5), 2, 3, rig.accent.mix(rig.ink, 55))
}

fn bowtie(brush: &mut Brush<'_>, rig: Rig, y: i32) -> Draw {
    let color = trim(rig).mix(Color::rgb(212, 56, 81), 74);
    for side in [-1, 1] {
        let x = 50 + side * 15;
        brush.tri((50 - side * 4, y), (x, y - 7), (x, y + 7), color)?;
        brush.line(
            (50 + side * 3, y),
            (50 + side * 8, y),
            2,
            color.mix(rig.ink, 90),
        )?;
    }
    brush.dot((50, y), 4, color.mix(rig.ink, 125))
}

fn eyepatch(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let x = face.eye_x(-1);
    let y = face.eyes;
    let radius = face.lens();
    // The band comes from the temple and runs above the *other* eye.
    let rim = if matches!(
        rig.style.kind(),
        AvatarKind::Knight | AvatarKind::Robot | AvatarKind::Astronaut
    ) {
        rig.light.mix(rig.accent, 105)
    } else {
        rig.ink
    };
    let far = if rig.style.kind() == AvatarKind::Frog {
        (face.eye_x(1) + 1, y - 11)
    } else {
        (50 + face.half * 3 / 4, y - radius - 5)
    };
    brush.line((50 - face.half + 2, y - 3), (x, y), 2, rim)?;
    brush.line((x, y - 2), far, 2, rim)?;
    if rim != rig.ink {
        brush.dot((x, y), radius + 1, rim)?;
    }
    brush.dot((x, y), radius, rig.ink)?;
    brush.line(
        (x - 3, y - 3),
        (x + 1, y - 4),
        2,
        rig.ink.mix(rig.light, 105),
    )
}

fn scarf(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let y = face.neck;
    let half = face.half * 3 / 5;
    let color = trim(rig).mix(Color::rgb(228, 64, 69), 128);
    let dark = color.mix(rig.ink, 95);
    let end = (y + 14).min(89);
    brush.polygon(&[(53, y), (63, y), (65, end), (55, end + 2)], dark)?;
    brush.line((56, end - 1), (64, end - 3), 2, color.mix(rig.light, 92))?;
    brush.line((50 - half, y), (50 + half, y), 9, color)?;
    brush.line((50 - half, y + 2), (50 + half, y + 2), 2, dark)
}

fn halo(brush: &mut Brush<'_>, rig: Rig, y: i32) -> Draw {
    let gold = Color::rgb(252, 175, 27).mix(rig.accent, 42);
    brush.ring((50, y), 12, 3, 2, gold)
}

fn horns(brush: &mut Brush<'_>, rig: Rig, y: i32) -> Draw {
    let horn = rig.accent.mix(Color::rgb(233, 61, 43), 195);
    let tip = (y - 14).max(20);
    // Both horns share a silhouette. The join is hidden inside the head.
    brush.silhouette(
        (17, tip),
        &[
            ((9, y + 13), (50, y + 18)),
            ((91, y + 13), (83, tip)),
            ((76, y + 2), (50, y + 3)),
            ((24, y + 2), (17, tip)),
        ],
        horn,
    )
}
