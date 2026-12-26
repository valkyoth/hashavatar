//! The ignored corpus requires a native device. Smoke tests allow headless builds.
#![cfg(any(
    all(feature = "metal", target_os = "macos"),
    all(feature = "vulkan", any(target_os = "linux", target_os = "windows"))
))]

use hashavatar_core::{
    AvatarBackground, AvatarKind, AvatarRequest, AvatarShape, AvatarStyle, PreparedAvatar,
    RgbaSurfaceMut,
};
use hashavatar_gpu::{
    AdapterKind, Backend, Fallback, GpuError, Policy,
    native::{Adapter, Outcome, Renderer},
};
use std::time::{Duration, Instant};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const POLICY: Policy = Policy {
    allow_software: true,
    max_total_bytes: 40 * 1024 * 1024,
    fallback: Fallback::Deny,
};
const WAIT: Duration = Duration::from_secs(30);

fn scene(
    w: u32,
    h: u32,
    kind: AvatarKind,
    bg: AvatarBackground,
    shape: AvatarShape,
) -> Result<PreparedAvatar> {
    let style = AvatarStyle::automatic(kind, bg, shape);
    let seed = u64::from(kind.catalog_id())
        | (u64::from(bg.catalog_id()) << 16)
        | (u64::from(shape.catalog_id()) << 32);
    Ok(AvatarRequest::new(w, h, seed, b"gpu-catalog", style)?.prepare()?)
}

fn render(renderer: &mut Renderer, avatar: &PreparedAvatar) -> Result<Vec<u8>> {
    let Outcome::Rendered(image) = renderer.render(avatar, POLICY, WAIT)? else {
        return Err("unexpected CPU fallback".into());
    };
    assert_eq!(image.dimensions(), (avatar.width(), avatar.height()));
    assert_eq!(image.pixels().len(), avatar.scene_report().rgba_bytes());
    #[cfg(target_os = "macos")]
    {
        assert_eq!(image.backend(), Backend::Metal);
        assert_eq!(image.contract_id(), "hashavatar/gpu/metal-wgsl-rgba8/v1");
    }
    #[cfg(not(target_os = "macos"))]
    {
        assert_eq!(image.backend(), Backend::Vulkan);
        assert_eq!(image.contract_id(), "hashavatar/gpu/vulkan-wgsl-rgba8/v1");
    }
    Ok(image.into_pixels())
}

#[derive(Default)]
struct Comparison {
    images: usize,
    pixels: usize,
}

impl Comparison {
    fn check(&mut self, avatar: &PreparedAvatar, actual: &[u8]) -> Result<()> {
        let mut canonical = vec![0; avatar.scene_report().rgba_bytes()];
        let stride = usize::try_from(avatar.width())? * 4;
        avatar.render_into(&mut RgbaSurfaceMut::new(
            &mut canonical,
            avatar.width(),
            avatar.height(),
            stride,
        )?)?;
        self.images += 1;
        self.pixels += canonical.len() / 4;
        assert!(
            canonical == actual,
            "CPU/GPU difference at {}x{} for {:?}: first differing byte {:?}",
            avatar.width(),
            avatar.height(),
            avatar.style(),
            canonical.iter().zip(actual).position(|(a, b)| a != b)
        );
        Ok(())
    }
}

#[test]
fn headless_or_real_device_smoke() -> Result<()> {
    let avatar = scene(
        65,
        81,
        AvatarKind::Robot,
        AvatarBackground::Ocean,
        AvatarShape::Hexagon,
    )?;
    for adapter in Adapter::enumerate() {
        let kind = adapter.kind();
        if kind == AdapterKind::Unknown || !adapter.supports_shader_int64() {
            continue;
        }
        let mut renderer = adapter.open()?;
        assert!(matches!(
            renderer.render(&avatar, POLICY, Duration::ZERO),
            Err(GpuError::Timeout)
        ));
        let tiny = Policy {
            max_total_bytes: 1,
            ..POLICY
        };
        assert!(matches!(
            renderer.render(&avatar, tiny, WAIT),
            Err(GpuError::BudgetExceeded)
        ));
        let fallback = Policy {
            fallback: Fallback::AllowCpu,
            ..tiny
        };
        assert!(matches!(
            renderer.render(&avatar, fallback, WAIT),
            Ok(Outcome::UseCpu(GpuError::BudgetExceeded))
        ));
        if kind == AdapterKind::Software {
            let strict = Policy {
                allow_software: false,
                ..POLICY
            };
            assert!(matches!(
                renderer.render(&avatar, strict, WAIT),
                Err(GpuError::AdapterRejected(AdapterKind::Software))
            ));
        }
        for (w, h) in [(79, 64), (64, 79)] {
            let edge = scene(
                w,
                h,
                AvatarKind::Cactus,
                AvatarBackground::Ocean,
                AvatarShape::Circle,
            )?;
            Comparison::default().check(&edge, &render(&mut renderer, &edge)?)?;
        }
        let first = render(&mut renderer, &avatar)?;
        Comparison::default().check(&avatar, &first)?;
        let other = scene(
            64,
            64,
            AvatarKind::Wizard,
            AvatarBackground::Transparent,
            AvatarShape::Circle,
        )?;
        Comparison::default().check(&other, &render(&mut renderer, &other)?)?;
        assert!(first == render(&mut renderer, &avatar)?);
    }
    Ok(())
}

#[test]
#[ignore = "requires an available native device; compares all adapters"]
fn differential_catalog() -> Result<()> {
    let mut devices = 0;
    for adapter in Adapter::enumerate() {
        if adapter.kind() == AdapterKind::Unknown || !adapter.supports_shader_int64() {
            continue;
        }
        println!("adapter: {} {:?}", adapter.name(), adapter.kind());
        #[cfg(target_os = "macos")]
        assert_eq!(adapter.kind(), AdapterKind::Hardware);
        let mut renderer = adapter.open()?;
        devices += 1;
        let mut stats = Comparison::default();
        for kind in AvatarKind::ALL {
            for bg in AvatarBackground::ALL {
                for shape in AvatarShape::ALL {
                    let avatar = scene(96, 80, kind, bg, shape)?;
                    stats.check(&avatar, &render(&mut renderer, &avatar)?)?;
                }
            }
        }
        let mut palettes = hashavatar_core::AvatarPalette::ALL.into_iter().cycle();
        let layers = stacks()?;
        let mut covered = 0;
        for kind in AvatarKind::ALL {
            for (w, h) in [(2048, 2048), (2048, 64), (64, 2048)] {
                let avatar = scene(w, h, kind, AvatarBackground::Ocean, AvatarShape::Hexagon)?;
                stats.check(&avatar, &render(&mut renderer, &avatar)?)?;
            }
            for expression in hashavatar_core::AvatarExpression::ALL {
                for &stack in &layers {
                    let style =
                        AvatarStyle::new(kind, AvatarBackground::Starry, AvatarShape::Squircle)
                            .with_palette(palettes.next().ok_or("no palettes")?)
                            .with_accessories(stack)
                            .with_expression(expression);
                    let request = AvatarRequest::new(64, 64, 7, b"catalog-matrix", style)?;
                    let Ok(avatar) = request.prepare() else {
                        continue;
                    };
                    stats.check(&avatar, &render(&mut renderer, &avatar)?)?;
                    covered += 1;
                }
            }
        }
        assert_eq!(covered, 19_451);
        // Cover every admitted row stride and dispatch tail in both directions.
        for (side, kind) in (64..=2048).zip(AvatarKind::ALL.into_iter().cycle()) {
            for (w, h) in [(side, 64), (64, side)] {
                let avatar = scene(w, h, kind, AvatarBackground::Ocean, AvatarShape::Circle)?;
                stats.check(&avatar, &render(&mut renderer, &avatar)?)?;
            }
        }
        for (w, h) in [
            (64, 64),
            (65, 129),
            (64, 2048),
            (2048, 64),
            (256, 256),
            (512, 512),
            (1024, 1024),
            (2048, 2048),
        ] {
            let avatar = scene(
                w,
                h,
                AvatarKind::Dragon,
                AvatarBackground::Transparent,
                AvatarShape::Circle,
            )?;
            let start = Instant::now();
            let image = render(&mut renderer, &avatar)?;
            println!("{w}x{h}: {:?}", start.elapsed());
            stats.check(&avatar, &image)?;
        }
        assert_eq!(stats.images, 25_537);
        assert_eq!(stats.pixels, 507_450_049);
        println!("images={} pixels={} changed=0", stats.images, stats.pixels);
    }
    assert!(
        devices > 0,
        "no native adapter available for differential testing"
    );
    Ok(())
}

// Enumerate each subset once; the strict resolver rejects conflicting slots.
fn stacks() -> Result<Vec<hashavatar_core::AccessoryStack>> {
    use hashavatar_core::{AccessoryStack, AvatarAccessory, MAX_ACCESSORY_LAYERS};
    let mut result = vec![AccessoryStack::new()];
    for item in AvatarAccessory::ALL {
        let count = result.len();
        for pos in 0..count {
            let mut stack = *result.get(pos).ok_or("missing stack")?;
            if stack.len() < MAX_ACCESSORY_LAYERS {
                stack.try_push(item)?;
                result.push(stack);
            }
        }
    }
    Ok(result)
}
