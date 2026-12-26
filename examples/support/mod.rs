//! Shared white-backed PPM canvas for the fixed-size visual review examples.

use hashavatar::{AvatarError, CanonicalRgbaImage};

pub(super) struct Sheet {
    width: usize,
    height: usize,
    pixels: Vec<[u8; 3]>,
}

impl Sheet {
    pub(super) fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![[255; 3]; width * height],
        }
    }

    pub(super) fn place(
        &mut self,
        x: usize,
        y: usize,
        image: &CanonicalRgbaImage,
    ) -> Result<(), AvatarError> {
        let width = image.width() as usize;
        let height = image.height() as usize;
        let right = x.checked_add(width).ok_or(AvatarError::InvalidSurface)?;
        if right > self.width || height > self.height.saturating_sub(y) {
            return Err(AvatarError::InvalidSurface);
        }

        let source = image.pixels().as_chunks::<4>().0.chunks_exact(width);
        let rows = self.pixels.chunks_exact_mut(self.width).skip(y);
        for (row, input) in rows.zip(source) {
            let output = row.get_mut(x..right).ok_or(AvatarError::InvalidSurface)?;
            for (pixel, &[r, g, b, a]) in output.iter_mut().zip(input) {
                let alpha = u32::from(a);
                *pixel = [r, g, b].map(|channel| {
                    let mixed = u32::from(channel) * alpha + 255 * (255 - alpha);
                    u8::try_from((mixed + 127) / 255).unwrap_or_default()
                });
            }
        }
        Ok(())
    }

    pub(super) fn into_ppm(self) -> Vec<u8> {
        let mut ppm = format!("P6\n{} {}\n255\n", self.width, self.height).into_bytes();
        ppm.extend_from_slice(self.pixels.as_flattened());
        ppm
    }
}
