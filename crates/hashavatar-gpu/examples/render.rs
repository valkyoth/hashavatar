//! Use --features metal on macOS or --features vulkan on Linux and Windows.
#![forbid(unsafe_code)]

#[cfg(any(
    all(feature = "metal", target_os = "macos"),
    all(feature = "vulkan", any(target_os = "linux", target_os = "windows"))
))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use hashavatar_core::{AvatarBackground, AvatarKind, AvatarRequest, AvatarShape, AvatarStyle};
    use hashavatar_gpu::{
        AdapterKind, Fallback, GpuError, Policy,
        native::{Adapter, Outcome},
    };
    use std::time::Duration;

    let policy = Policy {
        allow_software: true,
        max_total_bytes: 40 * 1024 * 1024,
        fallback: Fallback::Deny,
    };
    let adapter = Adapter::enumerate()
        .into_iter()
        .filter(|a| a.supports_shader_int64() && a.kind() != AdapterKind::Unknown)
        .min_by_key(|a| a.kind() != AdapterKind::Hardware)
        .ok_or(GpuError::NoAdapter)?;
    let mut renderer = adapter.open()?;
    let style = AvatarStyle::automatic(
        AvatarKind::Robot,
        AvatarBackground::Ocean,
        AvatarShape::Hexagon,
    );
    let avatar = AvatarRequest::new(129, 97, 5, b"example", style)?.prepare()?;
    match renderer.render(&avatar, policy, Duration::from_secs(10))? {
        Outcome::Rendered(image) if image.pixels().len() == avatar.scene_report().rgba_bytes() => {
            Ok(())
        }
        Outcome::Rendered(_) => Err("unexpected pixel count".into()),
        Outcome::UseCpu(reason) => Err(reason.into()),
    }
}

#[cfg(not(any(
    all(feature = "metal", target_os = "macos"),
    all(feature = "vulkan", any(target_os = "linux", target_os = "windows"))
)))]
fn main() -> Result<(), &'static str> {
    Err("enable metal on macOS or vulkan on Linux or Windows")
}
