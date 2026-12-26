use super::*;
use crate::scene::{Scene, SceneSink};

#[test]
fn surfaces_reject_short_stride_and_short_buffers() {
    let mut pixels = [0_u8; 64 * 64 * 4];
    assert!(matches!(
        RgbaSurfaceMut::new(&mut pixels, 64, 64, 255),
        Err(AvatarError::InvalidSurface)
    ));
    assert!(matches!(
        RgbaSurfaceMut::new(&mut pixels[..100], 64, 64, 256),
        Err(AvatarError::InvalidSurface)
    ));
}

#[test]
fn row_fills_match_point_sampling_without_writing_padding() -> Result<(), AvatarError> {
    use crate::fixed::Fixed;

    let start = Point::new(Fixed::from_integer(0)?, Fixed::from_integer(64)?);
    let gradient = |end| Paint::LinearGradient {
        start,
        end,
        start_color: Color::rgba(7, 201, 60, 42),
        end_color: Color::rgba(139, 23, 63, 240),
    };
    for paint in [
        Paint::Solid(Color::TRANSPARENT),
        gradient(Point::ZERO),
        gradient(Point::new(Fixed::from_integer(64)?, Fixed::ZERO)),
    ] {
        let mut scene = Scene::new(64, 64)?;
        scene.push(Command::Fill(paint))?;
        let visible = 64 * 4;
        let stride = visible + 13;
        // No final padding, some padding, and extra caller bytes after a row.
        for trailing in [0, 3, 19] {
            let mut storage = alloc::vec![0xaa; 63 * stride + visible + trailing];
            let mut surface = RgbaSurfaceMut::new(&mut storage, 64, 64, stride)?;
            render_scene_into(&scene.view(), &mut surface)?;
            for (y, row) in (0..64).zip(storage.chunks(stride)) {
                let (pixels, padding) = row.split_at(visible);
                for (x, pixel) in (0..64).zip(pixels.as_chunks::<4>().0) {
                    let sample = Point::new(Fixed::pixel_center(x)?, Fixed::pixel_center(y)?);
                    assert_eq!(*pixel, paint.sample(sample)?.channels());
                }
                assert!(padding.iter().all(|byte| *byte == 0xaa));
            }
            assert!(
                storage
                    .iter()
                    .rev()
                    .take(trailing)
                    .all(|byte| *byte == 0xaa)
            );
        }
    }
    Ok(())
}
