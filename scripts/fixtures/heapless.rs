//! Link-only probe: no standard library, allocator, or platform startup code.
#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use hashavatar_heapless::{AvatarError, AvatarRequest, AvatarStyle, SvgOptions, Workspace};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

struct Sink;

impl core::fmt::Write for Sink {
    fn write_str(&mut self, text: &str) -> core::fmt::Result {
        core::hint::black_box(text);
        Ok(())
    }
}

#[used]
static CHECK: fn(&[u8]) -> Result<(), AvatarError> = render;

fn render(id: &[u8]) -> Result<(), AvatarError> {
    let request = AvatarRequest::new(64, 64, 7, id, AvatarStyle::default())?;
    let mut workspace = Workspace::new();
    let mut pixels = [0; 64 * 64 * 4];
    let mut scene = workspace.prepare(&request)?;
    core::hint::black_box(scene.render_rgba_into(&mut pixels)?);
    scene.write_svg(&mut Sink, SvgOptions::default())
}
