use crate::{AvatarAccessory, AvatarAnchorPoint, AvatarAnchorSet, AvatarKind};

// The artwork is authored on a 100-unit square. Store each landmark once:
// the subject, expression and accessories all read this same set.
const fn anchors(
    spacing: u16,
    eye_y: u16,
    mouth_y: u16,
    top: u16,
    neck: u16,
    half_width: u16,
    radius: u16,
) -> AvatarAnchorSet {
    AvatarAnchorSet {
        left_eye: AvatarAnchorPoint::new((50 - spacing) * 100, eye_y * 100),
        right_eye: AvatarAnchorPoint::new((50 + spacing) * 100, eye_y * 100),
        mouth: AvatarAnchorPoint::new(5_000, mouth_y * 100),
        crown: AvatarAnchorPoint::new(5_000, top * 100),
        neck: AvatarAnchorPoint::new(5_000, neck * 100),
        face_width_basis_points: half_width * 200,
        eye_radius_basis_points: radius * 100,
    }
}

pub(crate) const fn anchors_for(kind: AvatarKind) -> Option<AvatarAnchorSet> {
    use AvatarKind::*;
    Some(match kind {
        //             eye x/y, mouth, brim, neck, half width, eye radius
        Cat => anchors(12, 50, 67, 33, 80, 31, 5),
        Dog => anchors(12, 49, 68, 32, 81, 32, 5),
        Robot => anchors(12, 48, 67, 31, 79, 29, 5),
        Fox => anchors(12, 50, 66, 33, 79, 30, 4),
        Alien => anchors(11, 48, 66, 30, 78, 26, 6),
        Monster => anchors(11, 49, 67, 33, 80, 29, 5),
        Ghost => anchors(10, 48, 64, 30, 76, 26, 4),
        Slime => anchors(11, 53, 68, 36, 80, 29, 4),
        Bird => anchors(10, 48, 63, 32, 76, 28, 4),
        Wizard => anchors(10, 51, 65, 36, 80, 25, 4),
        Skull => anchors(12, 48, 69, 30, 81, 28, 6),
        Frog => anchors(14, 40, 62, 28, 77, 30, 5),
        Panda => anchors(12, 50, 67, 33, 80, 30, 4),
        Octopus => anchors(11, 48, 63, 31, 75, 28, 4),
        Knight => anchors(11, 48, 67, 31, 80, 29, 4),
        Bear => anchors(12, 49, 67, 32, 80, 30, 5),
        Penguin => anchors(10, 46, 61, 30, 73, 26, 4),
        Dragon => anchors(12, 48, 68, 31, 81, 30, 5),
        Ninja => anchors(11, 49, 66, 31, 80, 30, 4),
        Astronaut => anchors(11, 48, 64, 30, 80, 32, 4),
        Paws | Planet | Rocket | Mushroom | Cactus | Cupcake | Pizza | Icecream | Diamond
        | CoffeeCup | Shield => return None,
    })
}

pub(crate) const fn accessory_offset_basis_points(
    kind: AvatarKind,
    accessory: AvatarAccessory,
) -> i16 {
    match (kind, accessory) {
        (AvatarKind::Frog, AvatarAccessory::Headphones) => 900,
        (AvatarKind::Penguin | AvatarKind::Knight, AvatarAccessory::Headphones) => 300,
        (AvatarKind::Frog, AvatarAccessory::Horns) => 100,
        _ => 0,
    }
}
