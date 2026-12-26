mod background;
mod brush;
mod families;
mod frame;
mod layers;
mod rig;
pub(crate) mod util;

use self::{brush::Brush, rig::Rig};
use crate::{
    AvatarError, AvatarTraitVector, AvatarZBand, LayoutReport, ResolvedStyle, scene::Scene,
};

pub(crate) fn compile_avatar_scene(
    width: u32,
    height: u32,
    style: ResolvedStyle,
    layout: &LayoutReport,
    traits: AvatarTraitVector,
) -> Result<Scene, AvatarError> {
    let mut scene = Scene::new(width, height)?;
    let frame = frame::begin(&mut scene, style.shape())?;
    background::compile(&mut scene, style, traits)?;
    let mut brush = Brush::new(&mut scene)?;
    let rig = Rig::new(style, traits);
    if let Some(anchors) = layout.anchors() {
        let face = anchors.into();
        layers::accessories(&mut brush, rig, face, layout, AvatarZBand::BehindSubject)?;
        families::face(&mut brush, rig, face)?;
        layers::expression(&mut brush, rig, face)?;
        layers::accessories(&mut brush, rig, face, layout, AvatarZBand::Foreground)?;
    } else {
        families::object(&mut brush, rig)?;
    }
    frame::finish(&mut scene, frame)?;
    Ok(scene)
}
