//! Keep the allocator counter isolated from other tests.
#![cfg(feature = "alloc")]

use hashavatar_core::{AvatarError, AvatarRequest, ReusableRgbaBuffer};
use stats_alloc::{INSTRUMENTED_SYSTEM, Region, StatsAlloc};

#[global_allocator]
static GLOBAL: &StatsAlloc<std::alloc::System> = &INSTRUMENTED_SYSTEM;

#[test]
fn growth_replaces_storage_without_reallocating_live_pixels() -> Result<(), AvatarError> {
    let small = AvatarRequest::new(128, 128, 1, b"small", Default::default())?.prepare()?;
    let large = AvatarRequest::new(256, 256, 1, b"large", Default::default())?.prepare()?;
    let mut scratch = ReusableRgbaBuffer::new();
    small.render_reusing(&mut scratch)?;
    assert!(scratch.pixels().iter().any(|byte| *byte != 0));

    let growth = Region::new(GLOBAL);
    large.render_reusing(&mut scratch)?;
    let stats = growth.change();
    assert_eq!(stats.reallocations, 0);
    assert_eq!((stats.allocations, stats.deallocations), (1, 1));
    assert_eq!(scratch.pixels(), large.render_rgba()?.pixels());

    let reuse = Region::new(GLOBAL);
    small.render_reusing(&mut scratch)?;
    let stats = reuse.change();
    assert_eq!(
        (stats.allocations, stats.reallocations, stats.deallocations),
        (0, 0, 0)
    );
    assert_eq!(scratch.pixels(), small.render_rgba()?.pixels());
    Ok(())
}
