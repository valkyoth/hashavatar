//! Caller storage contracts, including isolated no-alloc feature builds.
use hashavatar_heapless::*;

fn request(shape: AvatarShape) -> Result<AvatarRequest, AvatarError> {
    let style = AvatarStyle::new(AvatarKind::Robot, AvatarBackground::Ocean, shape);
    AvatarRequest::new(64, 64, 1, b"asset-user", style)
}

const LEN: usize = 64 * 64 * 4;

#[test]
fn capacity_failures_preserve_pixels_and_reuse_is_deterministic() -> Result<(), AvatarError> {
    let mut pixels = [17; LEN + 1];
    let mut workspace = Workspace::new();
    let req = request(AvatarShape::Circle)?;
    let required = req.storage_requirements()?;
    assert_eq!(
        Storage::<0, 0>::new().render(&req, &mut pixels),
        Err(AvatarError::SceneCapacityExceeded {
            required_commands: required.commands,
            required_paths: required.paths,
            available_commands: 0,
            available_paths: 0,
        })
    );
    let short = pixels
        .get_mut(..LEN - 1)
        .ok_or(AvatarError::InvalidSurface)?;
    assert_eq!(
        workspace.render(&req, short),
        Err(AvatarError::PixelCapacityExceeded {
            required: LEN,
            available: LEN - 1
        })
    );
    assert!(pixels.iter().all(|&b| b == 17));
    let mut expected = [0; LEN];
    workspace.render(&req, &mut expected)?;
    assert_eq!(
        workspace.prepare(&req)?.asset_key().to_string(),
        "ca4dfbab5e40205dc3e198e9770f7f8fcb55ef14d8e2320796d475a378fce03b"
    );
    for shape in AvatarShape::ALL {
        workspace.render(&request(shape)?, &mut pixels)?;
        assert!(workspace.render(&req, &mut pixels)? == expected);
        assert_eq!(pixels.last(), Some(&17));
    }
    Ok(())
}

#[test]
fn padded_rows_and_mismatched_surface() -> Result<(), AvatarError> {
    let mut workspace = Workspace::new();
    let req = request(AvatarShape::Squircle)?;
    let mut data = [111; 260 * 64];
    let mut wrong = RgbaSurfaceMut::new(&mut data, 65, 64, 260)?;
    assert_eq!(
        workspace.render_into(&req, &mut wrong),
        Err(AvatarError::InvalidSurface)
    );
    assert!(data.iter().all(|&b| b == 111));
    let mut expected = [0; LEN];
    workspace.render(&req, &mut expected)?;
    let mut surface = RgbaSurfaceMut::new(&mut data, 64, 64, 260)?;
    workspace.render_into(&req, &mut surface)?;
    for (row, reference) in data
        .as_chunks::<260>()
        .0
        .iter()
        .zip(expected.as_chunks::<256>().0)
    {
        assert_eq!(row.get(..256), Some(reference.as_slice()));
        assert_eq!(row.get(256..), Some([111; 4].as_slice()));
    }
    Ok(())
}

#[cfg(panic = "unwind")]
#[test]
fn reuse_after_interrupted_writer() -> Result<(), AvatarError> {
    struct Interrupted;
    impl core::fmt::Write for Interrupted {
        fn write_str(&mut self, _: &str) -> core::fmt::Result {
            std::panic::resume_unwind(Box::new(()))
        }
    }
    let mut workspace = Workspace::new();
    let mut pixels = [0; LEN];
    let req = request(AvatarShape::Hexagon)?;
    let mut before = [0; LEN];
    workspace.render(&req, &mut before)?;
    let interrupted = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        workspace
            .prepare(&req)?
            .write_svg(&mut Interrupted, SvgOptions::default())
    }));
    assert!(interrupted.is_err());
    assert!(workspace.render(&req, &mut pixels)? == before);
    Ok(())
}

#[test]
fn every_capacity_pair_handles_the_same_request() -> Result<(), AvatarError> {
    let req = request(AvatarShape::Squircle)?;
    let required = req.storage_requirements()?;
    let mut commands = [CommandSlot::EMPTY; MAX_COMMANDS + 1];
    let mut paths = [PathSlot::EMPTY; MAX_PATHS + 1];
    let mut scratch = RasterScratch::new();
    for c in 0..=commands.len() {
        for p in 0..=paths.len() {
            let result = req.prepare_in(
                commands.get_mut(..c).ok_or(AvatarError::InvalidScene)?,
                paths.get_mut(..p).ok_or(AvatarError::InvalidScene)?,
                &mut scratch,
            );
            if c < required.commands || p < required.paths {
                assert_eq!(
                    result.err(),
                    Some(AvatarError::SceneCapacityExceeded {
                        required_commands: required.commands,
                        required_paths: required.paths,
                        available_commands: c,
                        available_paths: p,
                    })
                );
            } else {
                let report = result?.scene_report();
                assert_eq!(report.command_count(), required.commands);
                assert_eq!(report.path_count(), required.paths);
            }
        }
    }
    Ok(())
}
