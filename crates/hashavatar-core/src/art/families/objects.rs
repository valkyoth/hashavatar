use super::{Brush, Draw, Rig};
use crate::{AvatarError, AvatarKind, paint::Color};

pub(super) fn compile(brush: &mut Brush<'_>, rig: Rig) -> Draw {
    match rig.style.kind() {
        AvatarKind::Paws => paws(brush, rig),
        AvatarKind::Planet => planet(brush, rig),
        AvatarKind::Rocket => rocket(brush, rig),
        AvatarKind::Mushroom => mushroom(brush, rig),
        AvatarKind::Cactus => cactus(brush, rig),
        AvatarKind::Cupcake => cupcake(brush, rig),
        AvatarKind::Pizza => pizza(brush, rig),
        AvatarKind::Icecream => icecream(brush, rig),
        AvatarKind::Diamond => diamond(brush, rig),
        AvatarKind::CoffeeCup => coffee(brush, rig),
        AvatarKind::Shield => shield(brush, rig),
        _ => Err(AvatarError::InvalidScene),
    }
}

fn paws(brush: &mut Brush<'_>, rig: Rig) -> Draw {
    let high = 24 + i32::from(rig.traits.proportion_a() % 4);
    for side in [-1, 1] {
        for (x, y) in [(12, high), (30, 43)] {
            let x = 50 + side * x;
            brush.oval((x, y), 9, 12, rig.shade())?;
            brush.oval((x, y), 6, 8, rig.secondary)?;
            brush.oval((x - 2, y - 4), 2, 2, rig.light)?;
        }
    }
    for (width, color) in [(14, rig.shade()), (10, rig.secondary)] {
        brush.dot((50, 58), width, color)?;
        for x in [39, 61] {
            brush.dot((x, 69), width, color)?;
        }
        brush.oval((50, 65), width, width - 1, color)?;
    }
    brush.oval((45, 56), 3, 2, rig.secondary.mix(rig.light, 144))
}

fn planet(brush: &mut Brush<'_>, rig: Rig) -> Draw {
    let radius = 23 + i32::from(rig.traits.proportion_a() % 5);
    let start = (12, 66);
    let end = (88, 34);
    brush.curve(start, (36, 27), end, 6, rig.secondary.mix(rig.ink, 64))?;
    brush.dot((50, 50), radius, rig.shade())?;
    brush.dot((48, 47), radius - 3, rig.primary)?;
    brush.oval((42, 38), 10, 4, rig.tint())?;
    brush.oval((52, 45), 18, 3, rig.accent)?;
    brush.oval((52, 66), 12, 2, rig.primary)?;
    brush.curve(start, (62, 70), end, 6, rig.secondary)?;
    brush.curve(
        (14, 65),
        (62, 68),
        (86, 34),
        1,
        rig.secondary.mix(rig.light, 145),
    )?;
    let x = 68 + i32::from(rig.traits.detail_a() % 7);
    brush.dot((x, 20), 4, rig.accent)?;
    brush.dot((24, 28), 2, rig.secondary)
}

fn rocket(brush: &mut Brush<'_>, rig: Rig) -> Draw {
    let tail = 84 + i32::from(rig.traits.proportion_a() % 7);
    let orange = rig.accent.mix(Color::rgb(248, 140, 32), 110);
    brush.tri((40, 67), (60, 67), (50, tail), orange)?;
    brush.tri(
        (45, 67),
        (55, 67),
        (50, tail - 6),
        Color::rgb(254, 226, 100),
    )?;
    for side in [-1, 1] {
        brush.tri(
            (50 + side * 9, 40),
            (50 + side * 29, 75),
            (50 + side * 7, 62),
            rig.secondary,
        )?;
    }
    brush.silhouette(
        (50, 10),
        &[
            ((80, 31), (65, 69)),
            ((50, 75), (35, 69)),
            ((20, 31), (50, 10)),
        ],
        rig.shade(),
    )?;
    brush.silhouette(
        (50, 12),
        &[
            ((77, 32), (63, 68)),
            ((50, 74), (37, 68)),
            ((23, 32), (50, 12)),
        ],
        rig.primary,
    )?;
    brush.silhouette(
        (50, 12),
        &[
            ((60, 20), (64, 31)),
            ((50, 27), (36, 31)),
            ((40, 20), (50, 12)),
        ],
        rig.secondary,
    )?;
    brush.line((40, 68), (60, 68), 5, rig.shade())?;
    brush.dot((50, 45), 11, rig.light)?;
    brush.dot((50, 45), 9, rig.ink)?;
    brush.dot((50, 45), 7, Color::rgb(79, 159, 197).mix(rig.secondary, 42))?;
    brush.dot((48, 43), 3, rig.light)
}

fn mushroom(brush: &mut Brush<'_>, rig: Rig) -> Draw {
    let stem = rig.secondary.mix(rig.light, 76);
    brush.oval((50, 65), 15, 21, stem.mix(rig.ink, 48))?;
    brush.oval((50, 65), 13, 19, stem)?;
    brush.silhouette(
        (15, 48),
        &[
            ((18, 15), (50, 15)),
            ((82, 15), (85, 48)),
            ((87, 60), (50, 60)),
            ((13, 60), (15, 48)),
        ],
        rig.primary,
    )?;
    brush.oval((50, 54), 33, 6, rig.shade())?;
    let y = 26 + i32::from(rig.traits.detail_b() % 6);
    for (x, y, radius) in [(30, 39, 6), (50, y, 8), (69, 38, 6)] {
        brush.dot((x, y), radius, rig.accent.mix(rig.light, 180))?;
    }
    brush.line((44, 66), (44, 74), 3, rig.light)
}

fn cactus(brush: &mut Brush<'_>, rig: Rig) -> Draw {
    let height = 33 + i32::from(rig.traits.proportion_b() % 7);
    for (x, y) in [(26, height + 5), (74, height - 3)] {
        brush.line((x, y), (x, y + 13), 13, rig.primary)?;
        brush.line((x, y + 13), (50, y + 13), 13, rig.primary)?;
        brush.line((x - 2, y), (x - 2, y + 9), 2, rig.tint())?;
    }
    brush.line((50, 29), (50, 70), 22, rig.primary)?;
    brush.line((46, 28), (46, 62), 3, rig.tint())?;
    brush.line((54, 29), (54, 62), 3, rig.shade())?;
    for (x, y) in [(46, 20), (52, 15), (57, 21)] {
        brush.dot((x, y), 5, rig.accent)?;
    }
    brush.dot((52, 21), 3, Color::rgb(252, 205, 79))?;
    let pot = Color::rgb(210, 113, 80).mix(rig.secondary, 93);
    brush.polygon(&[(31, 68), (69, 68), (63, 86), (37, 86)], pot)?;
    brush.line((30, 68), (70, 68), 7, pot.mix(rig.ink, 56))?;
    brush.line((38, 77), (62, 77), 2, rig.light)
}

fn cupcake(brush: &mut Brush<'_>, rig: Rig) -> Draw {
    brush.polygon(&[(26, 50), (74, 50), (66, 83), (34, 83)], rig.primary)?;
    for x in [-2, -1, 0, 1, 2] {
        brush.line((50 + x * 8, 58), (50 + x * 6, 79), 2, rig.tint())?;
    }
    for (x, y, radius) in [(32, 49, 12), (68, 49, 12), (50, 48, 15), (50, 35, 16)] {
        brush.dot((x, y), radius, rig.secondary)?;
    }
    let y = 39 + i32::from(rig.traits.detail_a() % 5);
    for (x, y) in [(32, 46), (42, 34), (51, y), (62, 38), (66, 51), (45, 53)] {
        brush.line((x, y), (x + 2, y + 2), 2, rig.light)?;
    }
    brush.line((51, 18), (56, 10), 2, rig.ink)?;
    brush.dot((50, 20), 8, rig.accent)?;
    brush.dot((48, 18), 2, rig.light)
}

fn pizza(brush: &mut Brush<'_>, rig: Rig) -> Draw {
    brush.tri((50, 86), (19, 26), (81, 26), rig.primary)?;
    brush.tri((50, 81), (24, 28), (76, 28), rig.secondary)?;
    brush.curve((22, 28), (50, 14), (78, 28), 14, rig.primary)?;
    brush.curve((24, 26), (50, 14), (76, 26), 3, rig.tint())?;
    let x = 48 + i32::from(rig.traits.detail_a() % 5);
    for (x, y) in [(40, 39), (61, 43), (x, 61)] {
        brush.dot((x, y), 6, rig.accent)?;
        brush.dot((x - 1, y - 2), 1, rig.accent.mix(rig.light, 156))?;
    }
    for (x, y) in [(54, 32), (45, 49), (56, 54)] {
        brush.line((x, y), (x + 2, y + 2), 2, rig.shade())?;
    }
    Ok(())
}

fn icecream(brush: &mut Brush<'_>, rig: Rig) -> Draw {
    let cone = Color::rgb(210, 149, 83).mix(rig.secondary, 106);
    let waffle = cone.mix(rig.ink, 65);
    brush.tri((30, 46), (70, 46), (50, 88), cone)?;
    for (start, end) in [(36, (54, 77)), (43, (57, 70)), (50, (60, 64))] {
        brush.line((start, 57), end, 1, waffle)?;
        brush.line((100 - start, 57), (100 - end.0, end.1), 1, waffle)?;
    }
    brush.dot((50, 37), 23, rig.primary)?;
    let drip = 51 + i32::from(rig.traits.detail_a() % 6);
    for (x, y) in [(31, 46), (42, drip), (55, 50), (68, 46)] {
        brush.dot((x, y), 8, rig.primary)?;
    }
    brush.oval((42, 26), 7, 4, rig.tint())?;
    for (x, y) in [(32, 38), (58, 25), (49, 42), (65, 36)] {
        brush.line((x, y), (x + 2, y + 2), 2, rig.accent)?;
    }
    Ok(())
}

fn diamond(brush: &mut Brush<'_>, rig: Rig) -> Draw {
    let y = 39 + i32::from(rig.traits.proportion_a() % 5);
    let tip = (50, 82);
    brush.polygon(&[(14, y), (31, 20), (69, 20), (86, y)], rig.secondary)?;
    brush.tri((14, y), (86, y), tip, rig.primary)?;
    brush.tri((14, y), (31, 20), (36, y), rig.tint())?;
    brush.tri((36, y), (50, 20), (64, y), rig.light.mix(rig.primary, 72))?;
    brush.tri((64, y), (69, 20), (86, y), rig.primary)?;
    brush.tri((36, y), (64, y), tip, rig.secondary)?;
    brush.tri((64, y), (86, y), tip, rig.accent)?;
    brush.line((15, y), (85, y), 1, rig.light)
}

fn coffee(brush: &mut Brush<'_>, rig: Rig) -> Draw {
    brush.ring((71, 54), 11, 12, 6, rig.shade())?;
    brush.rect((23, 39), (67, 59), rig.primary)?;
    brush.oval((45, 59), 22, 19, rig.primary)?;
    brush.oval((45, 39), 22, 7, rig.tint())?;
    brush.oval((45, 39), 18, 5, rig.secondary.mix(rig.ink, 95))?;
    brush.oval((45, 38), 9, 2, rig.accent)?;
    brush.line((30, 49), (30, 59), 3, rig.tint())?;
    brush.line((20, 78), (78, 78), 5, rig.shade())?;
    for x in [35, 45, 55] {
        let start = 13 + i32::from(rig.traits.detail_b() % 5);
        brush.curves(
            (x, 29),
            &[((x + 4, 25), (x, 21)), ((x - 3, 18), (x, start))],
            2,
            rig.shade(),
        )?;
    }
    Ok(())
}

fn shield(brush: &mut Brush<'_>, rig: Rig) -> Draw {
    brush.polygon(
        &[(50, 87), (22, 66), (17, 26), (50, 13), (83, 26), (78, 66)],
        rig.shade(),
    )?;
    brush.polygon(
        &[(50, 81), (26, 63), (22, 29), (50, 18), (78, 29), (74, 63)],
        rig.secondary,
    )?;
    brush.polygon(
        &[(50, 76), (30, 61), (27, 32), (50, 23), (73, 32), (70, 61)],
        rig.primary,
    )?;
    brush.polygon(&[(50, 76), (50, 23), (73, 32), (70, 61)], rig.shade())?;
    let length = 61 + i32::from(rig.traits.detail_b() % 6);
    brush.line((50, 34), (50, length), 7, rig.accent)?;
    brush.line((37, 45), (63, 45), 7, rig.accent)
}
