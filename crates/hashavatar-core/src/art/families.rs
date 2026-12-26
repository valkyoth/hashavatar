mod creatures;
mod faces;
mod objects;

use super::{
    brush::{Brush, Draw},
    rig::{Face, Rig},
};
use crate::AvatarKind;

pub(super) fn face(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    match rig.style.kind() {
        AvatarKind::Ghost
        | AvatarKind::Slime
        | AvatarKind::Bird
        | AvatarKind::Octopus
        | AvatarKind::Penguin => creatures::compile(brush, rig, face),
        _ => faces::compile(brush, rig, face),
    }
}

pub(super) fn object(brush: &mut Brush<'_>, rig: Rig) -> Draw {
    objects::compile(brush, rig)
}
