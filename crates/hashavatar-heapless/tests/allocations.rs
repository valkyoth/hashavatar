//! Isolate the allocator counter in its own single-test process.
use core::fmt::{self, Write};
use hashavatar_heapless::*;
use stats_alloc::{INSTRUMENTED_SYSTEM, Region, StatsAlloc};

#[global_allocator]
static GLOBAL: &StatsAlloc<std::alloc::System> = &INSTRUMENTED_SYSTEM;

struct Counter(usize);
impl Write for Counter {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.0 += text.len();
        Ok(())
    }
}

#[test]
fn no_allocations_from_identity_through_both_outputs() -> Result<(), AvatarError> {
    let control = Region::new(GLOBAL);
    drop(std::hint::black_box(vec![0u8; 16]));
    assert!(control.change().allocations > 0);

    let region = Region::new(GLOBAL);
    let mut workspace = Workspace::new();
    let mut pixels = [0; 64 * 64 * 4];
    for kind in AvatarKind::ALL {
        let automatic =
            AvatarStyle::automatic(kind, AvatarBackground::Starry, AvatarShape::Hexagon);
        let identity = AvatarIdentity::with_namespace(
            [1; MAX_NAMESPACE_COMPONENT_BYTES],
            [2; MAX_NAMESPACE_COMPONENT_BYTES],
            [3; MAX_IDENTITY_BYTES],
        )?;
        let style = AvatarStyle::new(kind, AvatarBackground::PolkaDot, AvatarShape::Squircle);
        let style = if kind.capabilities().has_face_anchors() {
            use AvatarAccessory::*;
            let stack = AccessoryStack::from_slice(&[Glasses, Hat, Halo, Headphones])?;
            assert_eq!(stack.len(), MAX_ACCESSORY_LAYERS);
            style.with_accessories(stack)
        } else {
            style
        };
        let request = AvatarRequest::builder(identity)
            .size(64, 64)
            .style(style)
            .build()?;
        let required = request.storage_requirements()?;
        assert!(Storage::<0, 0>::new().prepare(&request).is_err());
        let mut scene = workspace.prepare(&request)?;
        assert!(scene.render_rgba_into(&mut []).is_err());
        let rgba = scene.render_rgba_into(&mut pixels)?;
        assert_eq!(rgba.len(), required.rgba_bytes);
        let mut sink = Counter(0);
        scene.write_svg(&mut sink, SvgOptions::default())?;
        assert!(sink.0 > 0);
        assert!(
            write!(
                sink,
                "{} {:?}",
                scene.asset_key(),
                scene.identity_cache_key()
            )
            .is_ok()
        );
        let automatic = AvatarRequest::new(64, 64, 7, b"automatic", automatic)?;
        let mut surface = RgbaSurfaceMut::new(&mut pixels, 64, 64, 256)?;
        workspace.render_into(&automatic, &mut surface)?;
        std::hint::black_box(surface.pixel_digest()?.as_bytes());
    }
    let stats = region.change();
    assert_eq!(
        (stats.allocations, stats.reallocations, stats.deallocations),
        (0, 0, 0)
    );
    Ok(())
}
