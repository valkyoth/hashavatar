//! Negotiation and boundary behavior without a device or graphics library.

use hashavatar_core::{
    AvatarBackground, AvatarError, AvatarKind, AvatarRequest, AvatarShape, AvatarStyle,
    PreparedAvatar,
    backend::v1::{Clip, Command},
};
use hashavatar_gpu::{
    AdapterKind, Backend, Decision, DeviceProfile, DeviceStatus, Fallback, Feature, Features,
    GpuError, Limits, PROTOCOL_VERSION, Policy, Requirements,
};

fn avatar(w: u32, h: u32) -> Result<PreparedAvatar, AvatarError> {
    let style = AvatarStyle::automatic(
        AvatarKind::Robot,
        AvatarBackground::Ocean,
        AvatarShape::Hexagon,
    );
    AvatarRequest::new(w, h, 5, b"gpu-test", style)?.prepare()
}

fn profile(req: Requirements) -> DeviceProfile {
    let [x, y] = req.workgroups();
    let largest = req.output_bytes().max(req.scene_bytes());
    DeviceProfile {
        backend: Backend::Vulkan,
        adapter: AdapterKind::Hardware,
        protocol_version: PROTOCOL_VERSION,
        features: req.features(),
        max_clip_depth: req.clip_depth(),
        max_opacity_depth: req.opacity_depth(),
        rgba8_readback: true,
        limits: Limits {
            max_buffer_bytes: largest,
            max_storage_binding_bytes: largest,
            max_storage_buffers: 2,
            max_workgroup_size: [8, 8],
            max_invocations: 64,
            max_workgroups_per_dimension: x.max(y),
        },
    }
}

fn strict(req: Requirements) -> Policy {
    Policy {
        allow_software: false,
        fallback: Fallback::Deny,
        max_total_bytes: req.total_bytes(),
    }
}

#[test]
fn headless_lost_and_unavailable_never_fall_back_implicitly() -> Result<(), AvatarError> {
    let req = Requirements::for_avatar(&avatar(64, 64)?)?;
    for (status, error) in [
        (DeviceStatus::NoAdapter, GpuError::NoAdapter),
        (DeviceStatus::Lost, GpuError::DeviceLost),
        (DeviceStatus::Unavailable, GpuError::DeviceUnavailable),
    ] {
        assert_eq!(req.negotiate(status, strict(req)), Err(error));
        let policy = Policy {
            fallback: Fallback::AllowCpu,
            ..strict(req)
        };
        assert_eq!(req.negotiate(status, policy), Ok(Decision::UseCpu(error)));
    }
    Ok(())
}

#[test]
fn software_is_not_hardware_or_cpu_fallback() -> Result<(), AvatarError> {
    let req = Requirements::for_avatar(&avatar(64, 64)?)?;
    let software = DeviceStatus::Available(DeviceProfile {
        adapter: AdapterKind::Software,
        ..profile(req)
    });
    assert_eq!(
        req.negotiate(software, strict(req)),
        Err(GpuError::AdapterRejected(AdapterKind::Software))
    );
    let policy = Policy {
        allow_software: true,
        ..strict(req)
    };
    assert_eq!(
        req.negotiate(software, policy),
        Ok(Decision::Compatible {
            backend: Backend::Vulkan,
            adapter: AdapterKind::Software
        })
    );
    let unknown = DeviceStatus::Available(DeviceProfile {
        adapter: AdapterKind::Unknown,
        ..profile(req)
    });
    assert_eq!(
        req.negotiate(unknown, policy),
        Err(GpuError::AdapterRejected(AdapterKind::Unknown))
    );
    Ok(())
}

#[test]
fn exact_and_short_limits() -> Result<(), AvatarError> {
    let req = Requirements::for_avatar(&avatar(65, 81)?)?;
    assert_eq!(req.padded_row_bytes(), 512);
    assert_eq!(req.output_bytes(), 512 * 81);
    assert_eq!(
        req.total_bytes(),
        req.scene_bytes() + 2 * req.output_bytes()
    );
    assert_eq!(req.workgroups(), [9, 11]);
    let device = profile(req);
    let status = DeviceStatus::Available(device);
    assert_eq!(
        req.negotiate(status, strict(req)),
        Ok(Decision::Compatible {
            backend: Backend::Vulkan,
            adapter: AdapterKind::Hardware
        })
    );
    let policy = Policy {
        max_total_bytes: req.total_bytes() - 1,
        ..strict(req)
    };
    assert_eq!(req.negotiate(status, policy), Err(GpuError::BudgetExceeded));
    assert_eq!(
        req.negotiate(
            status,
            Policy {
                fallback: Fallback::AllowCpu,
                ..policy
            }
        ),
        Ok(Decision::UseCpu(GpuError::BudgetExceeded))
    );
    let lim = device.limits;
    for (limits, error) in [
        (
            Limits {
                max_buffer_bytes: lim.max_buffer_bytes - 1,
                ..lim
            },
            GpuError::BufferLimit,
        ),
        (
            Limits {
                max_storage_binding_bytes: lim.max_storage_binding_bytes - 1,
                ..lim
            },
            GpuError::BindingLimit,
        ),
        (
            Limits {
                max_workgroups_per_dimension: 10,
                ..lim
            },
            GpuError::DispatchLimit,
        ),
        (
            Limits {
                max_storage_buffers: 1,
                ..lim
            },
            GpuError::ComputeLimits,
        ),
        (
            Limits {
                max_invocations: 63,
                ..lim
            },
            GpuError::ComputeLimits,
        ),
        (
            Limits {
                max_workgroup_size: [8, 7],
                ..lim
            },
            GpuError::ComputeLimits,
        ),
        (
            Limits {
                max_workgroup_size: [0, u32::MAX],
                ..lim
            },
            GpuError::ComputeLimits,
        ),
    ] {
        assert_eq!(
            req.negotiate(
                DeviceStatus::Available(DeviceProfile { limits, ..device }),
                strict(req)
            ),
            Err(error)
        );
    }
    Ok(())
}

#[test]
fn unsupported_capabilities_report_the_reason() -> Result<(), AvatarError> {
    let req = Requirements::for_avatar(&avatar(64, 2048)?)?;
    let device = profile(req);
    assert!(req.features().contains(Feature::Clip));
    let missing = Features::NONE.with(Feature::Clip);
    for (candidate, error) in [
        (
            DeviceProfile {
                protocol_version: 0,
                ..device
            },
            GpuError::ProtocolMismatch(0),
        ),
        (
            DeviceProfile {
                rgba8_readback: false,
                ..device
            },
            GpuError::UnsupportedOutput,
        ),
        (
            DeviceProfile {
                features: Features::ALL.without(Feature::Clip),
                ..device
            },
            GpuError::UnsupportedFeatures(missing),
        ),
        (
            DeviceProfile {
                max_clip_depth: 0,
                ..device
            },
            GpuError::StackDepth,
        ),
    ] {
        assert_eq!(
            req.negotiate(DeviceStatus::Available(candidate), strict(req)),
            Err(error)
        );
    }
    Ok(())
}

#[test]
fn dimension_edges() -> Result<(), AvatarError> {
    for (w, h) in [(64, 64), (64, 2048), (2048, 64), (2048, 2048)] {
        let req = Requirements::for_avatar(&avatar(w, h)?)?;
        assert_eq!(req.output_bytes(), u64::from(w) * u64::from(h) * 4);
        assert_eq!(req.workgroups(), [w / 8, h / 8]);
        assert!(
            req.negotiate(DeviceStatus::Available(profile(req)), strict(req))
                .is_ok()
        );
    }
    Ok(())
}

#[test]
fn catalog_commands_and_budgets_are_consistent() -> Result<(), AvatarError> {
    for kind in AvatarKind::ALL {
        for bg in AvatarBackground::ALL {
            for shape in AvatarShape::ALL {
                let style = AvatarStyle::automatic(kind, bg, shape);
                let prepared = AvatarRequest::new(97, 81, 11, b"gpu", style)?.prepare()?;
                let scene = prepared.backend_scene_v1();
                assert_eq!(scene.dimensions(), (97, 81));
                assert_eq!(scene.report(), prepared.scene_report());
                assert!(scene.commands()?.eq(scene.commands()?));
                let mut count = 0;
                let mut points = 0;
                for command in scene.commands()? {
                    let command = command?;
                    assert_eq!(matches!(command, Command::Fill(_)), count == 0);
                    count += 1;
                    if let Command::Path(path, ..) | Command::PushClip(Clip::Path(path)) = command {
                        points += path.points().count();
                    }
                }
                assert_eq!(count, scene.report().command_count());
                let req = Requirements::for_avatar(&prepared)?;
                assert_eq!(
                    req.scene_bytes(),
                    64 + 128 * u64::try_from(count).map_err(|_| AvatarError::NumericRange)?
                        + 8 * u64::try_from(points).map_err(|_| AvatarError::NumericRange)?
                );
                assert_eq!(req.clip_depth(), scene.report().maximum_clip_depth());
                assert_eq!(req.opacity_depth(), scene.report().maximum_opacity_depth());
                assert!(
                    req.negotiate(DeviceStatus::Available(profile(req)), strict(req))
                        .is_ok()
                );
            }
        }
    }
    Ok(())
}
