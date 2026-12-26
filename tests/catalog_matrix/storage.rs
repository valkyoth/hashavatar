//! Every admitted layer set, including all maximum stacks, uses real storage.

use super::*;
use hashavatar_heapless::{CommandSlot, MAX_COMMANDS, MAX_PATHS, PathSlot, RasterScratch};

pub(super) fn check_slots(
    style: AvatarStyle,
    reference: &PreparedAvatar,
) -> Result<(), AvatarError> {
    let request = AvatarRequest::new(MAX_DIMENSION, MAX_DIMENSION, 7, b"catalog-matrix", style)?;
    let report = reference.scene_report();
    let (c, p) = (report.command_count(), report.path_count());
    let required = request.storage_requirements()?;
    assert_eq!(
        (required.commands, required.paths, required.rgba_bytes),
        (c, p, report.rgba_bytes())
    );
    let mut commands = [CommandSlot::EMPTY; MAX_COMMANDS + 1];
    let mut paths = [PathSlot::EMPTY; MAX_PATHS + 1];
    let mut scratch = RasterScratch::new();
    for (available_commands, available_paths) in [
        (c - 1, p),
        (c, p - 1),
        (0, 0),
        (c, p),
        (MAX_COMMANDS + 1, MAX_PATHS + 1),
    ] {
        let result = request.prepare_in(
            commands
                .get_mut(..available_commands)
                .ok_or(AvatarError::InvalidScene)?,
            paths
                .get_mut(..available_paths)
                .ok_or(AvatarError::InvalidScene)?,
            &mut scratch,
        );
        if available_commands < c || available_paths < p {
            assert_eq!(
                result.err(),
                Some(AvatarError::SceneCapacityExceeded {
                    required_commands: c,
                    required_paths: p,
                    available_commands,
                    available_paths,
                }),
                "{style:?}"
            );
        } else {
            let stored = result?;
            assert_eq!(stored.scene_report(), report);
            assert_eq!(stored.asset_key(), reference.asset_key());
            assert_eq!(stored.layout_report(), reference.layout_report());
            assert_eq!(stored.resolved_style(), reference.resolved_style());
        }
    }
    Ok(())
}
