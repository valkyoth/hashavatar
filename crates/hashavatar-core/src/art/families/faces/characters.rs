use super::{AvatarAccessory, Brush, Draw, Face, Rig};

pub(super) fn wizard(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let beard = rig.light.mix(rig.tint(), 40);
    let hair = beard.mix(rig.ink, 75);
    let length = 85 + i32::from(rig.traits.detail_a() % 6);
    brush.oval((50, 54), 25, 28, hair)?;
    brush.tri((26, 62), (74, 62), (50, length), hair)?;
    brush.oval((50, 52), 22, 23, rig.secondary)?;
    // Make the beard part of the face and leave a continuous light space
    // around the mouth for every expression.
    brush.tri((29, 62), (71, 62), (50, length - 2), beard)?;
    brush.oval((50, 67), 18, 12, beard)?;
    for side in [-1, 1] {
        brush.oval((50 + side * 17, 61), 6, 12, beard)?;
    }
    brush.oval((50, 58), 4, 3, rig.secondary.mix(rig.ink, 54))?;
    if !rig.headwear() {
        let tip = if rig.has(AvatarAccessory::Halo) {
            23
        } else {
            10
        };
        let x = 56 + i32::from(rig.traits.detail_b() % 8);
        brush.tri((25, 37), (x, tip), (72, 37), rig.primary)?;
        brush.tri((x, tip), (x + 9, tip + 9), (x - 4, tip + 8), rig.primary)?;
        brush.dot((x + 9, tip + 9), 3, rig.accent)?;
        brush.line((29, 34), (71, 34), 5, rig.accent)?;
        brush.line((22, 38), (78, 38), 5, rig.primary)?;
        if !rig.has(AvatarAccessory::Halo) {
            brush.dot((51, 26), 4, rig.light)?;
            brush.dot((53, 24), 3, rig.primary)?;
        }
    }
    if rig.native_mouth() {
        brush.curve(
            (44, face.mouth),
            (50, face.mouth + 8),
            (56, face.mouth),
            2,
            rig.ink,
        )?;
    }
    Ok(())
}

pub(super) fn knight(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    if !rig.headwear() && !rig.has(AvatarAccessory::Halo) && !rig.has(AvatarAccessory::Headphones) {
        let x = 31 + i32::from(rig.traits.detail_a() % 5);
        brush.curve((50, 23), (46, 9), (x, 21), 9, rig.accent)?;
        brush.tri((x - 3, 18), (x - 6, 30), (x + 7, 17), rig.accent)?;
        brush.line((46, 23), (54, 23), 5, rig.secondary)?;
    }
    brush.dot((50, 49), 28, rig.primary)?;
    brush.rect((22, 47), (78, 74), rig.primary)?;
    brush.tri((22, 74), (78, 74), (50, 82), rig.primary)?;
    brush.tri((50, 54), (78, 74), (50, 82), rig.shade())?;
    brush.line((50, 25), (50, 36), 4, rig.tint())?;
    brush.rect((22, face.eyes - 10), (78, face.eyes + 10), rig.ink)?;
    for x in [23, 77] {
        brush.dot((x, 48), 4, rig.secondary)?;
        brush.dot((x, 48), 2, rig.light)?;
    }
    if rig.native_mouth() {
        for x in [38, 44, 50, 56, 62] {
            let end = if x == 38 || x == 62 {
                face.mouth + 3
            } else {
                face.mouth + 6
            };
            brush.line((x, face.mouth - 4), (x, end), 3, rig.ink)?;
        }
    }
    Ok(())
}

pub(super) fn ninja(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let side = if rig.traits.detail_a() % 2 == 0 {
        -1
    } else {
        1
    };
    let x = 50 + side * 25;
    brush.tri(
        (x, 44),
        (x + side * 14, 31),
        (x + side * 11, 42),
        rig.primary,
    )?;
    brush.tri(
        (x, 44),
        (x + side * 11, 45),
        (x + side * 13, 54),
        rig.primary,
    )?;
    let hood = rig.ink.mix(rig.primary, 38);
    brush.oval((50, 53), 31, 30, hood.mix(rig.light, 65))?;
    brush.oval((50, 53), 29, 28, hood)?;
    brush.line((31, 37), (69, 37), 9, rig.primary)?;
    brush.line(
        (36, face.eyes),
        (64, face.eyes),
        19,
        rig.secondary.mix(rig.light, 81),
    )?;
    if rig.native_mouth() {
        brush.line((41, 65), (54, 68), 2, hood.mix(rig.light, 50))?;
    }
    Ok(())
}

pub(super) fn astronaut(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    let helmet = rig.secondary.mix(rig.light, 140);
    brush.line((38, 81), (62, 81), 9, rig.accent)?;
    brush.line((40, 84), (60, 84), 3, rig.ink)?;
    for x in [21, 79] {
        brush.line((x, 45), (x, 57), 11, rig.secondary.mix(rig.ink, 84))?;
        brush.dot((x, 52), 3, rig.accent)?;
    }
    brush.dot((50, 51), 32, helmet.mix(rig.ink, 66))?;
    brush.dot((50, 51), 31, helmet)?;
    brush.dot((50, 51), 26, rig.ink)?;
    brush.dot((50, 51), 23, rig.primary.mix(rig.ink, 80))?;
    let x = 38 + i32::from(rig.traits.detail_b() % 7);
    brush.oval((x, 34), 5, 2, rig.tint())?;
    if rig.native_mouth() {
        brush.curve(
            (44, face.mouth - 2),
            (50, face.mouth + 5),
            (56, face.mouth - 2),
            2,
            rig.light,
        )?;
    }
    Ok(())
}
