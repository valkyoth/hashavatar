mod accessories;
mod expressions;

use super::{
    brush::{Brush, Draw},
    rig::{Face, Rig},
};
use crate::{AvatarZBand, LayoutReport};

pub(super) fn accessories(
    brush: &mut Brush<'_>,
    rig: Rig,
    face: Face,
    layout: &LayoutReport,
    band: AvatarZBand,
) -> Draw {
    for decision in layout.accessory_decisions() {
        if decision.z_band() == band
            && let Some(accessory) = decision.effective()
        {
            let offset = i32::from(decision.vertical_adjustment_basis_points()) / 100;
            accessories::compile(brush, rig, face, accessory, offset)?;
        }
    }
    Ok(())
}

pub(super) fn expression(brush: &mut Brush<'_>, rig: Rig, face: Face) -> Draw {
    expressions::compile(brush, rig, face)
}
