//! Geometric and color checks independent of pixel snapshots.

use hashavatar::{
    AccessoryStack, AvatarAccessory::*, AvatarAnchorPoint, AvatarBackground, AvatarError,
    AvatarExpression, AvatarKind, AvatarPalette, AvatarRequest, AvatarShape, AvatarStyle,
    CanonicalRgbaImage, PreparedAvatar,
};
use std::collections::HashSet;

fn base(kind: AvatarKind) -> AvatarStyle {
    AvatarStyle::new(kind, AvatarBackground::Transparent, AvatarShape::Square)
}

fn prepare(style: AvatarStyle, width: u32, height: u32) -> Result<PreparedAvatar, AvatarError> {
    AvatarRequest::new(width, height, 7, b"landmarks", style)?.prepare()
}

fn faces() -> impl Iterator<Item = AvatarKind> {
    AvatarKind::ALL
        .into_iter()
        .filter(|kind| kind.capabilities().has_face_anchors())
}

#[test]
fn circular_backgrounds_stay_with_the_subject_on_wide_and_tall_surfaces() -> Result<(), AvatarError>
{
    for background in AvatarBackground::ALL {
        let style = AvatarStyle::new(AvatarKind::Planet, background, AvatarShape::Circle);
        let square = prepare(style, 64, 64)?.render_rgba()?;
        for (width, height) in [(2048, 64), (64, 2048)] {
            let image = prepare(style, width, height)?.render_rgba()?;
            let offset = (width as usize - 64) / 2 * 4;
            let middle = image
                .pixels()
                .chunks_exact(width as usize * 4)
                .skip((height as usize - 64) / 2)
                .take(64)
                .flat_map(|row| row.iter().skip(offset).take(64 * 4));
            assert!(
                middle.eq(square.pixels()),
                "{background:?} at {width}x{height}"
            );
        }
    }
    Ok(())
}

#[test]
fn stars_are_visible_outside_the_silhouette_at_minimum_size() -> Result<(), AvatarError> {
    for (kind, shape, seed) in [
        (AvatarKind::Robot, AvatarShape::Hexagon, 102),
        (AvatarKind::Bear, AvatarShape::Circle, 198),
        (AvatarKind::Shield, AvatarShape::Hexagon, 10),
        (AvatarKind::Paws, AvatarShape::Hexagon, 156),
    ] {
        let render = |background| {
            let style = AvatarStyle::new(kind, background, shape);
            AvatarRequest::new(64, 64, seed, b"star-review", style)?
                .prepare()?
                .render_rgba()
        };
        let subject = render(AvatarBackground::Transparent)?;
        let stars = render(AvatarBackground::Starry)?;
        let visible = subject
            .pixels()
            .as_chunks::<4>()
            .0
            .iter()
            .zip(stars.pixels().as_chunks::<4>().0)
            .filter(|(a, b)| a[3] == 0 && b[3] != 0 && b[0] > 100)
            .count();
        assert!(visible >= 5, "{kind:?}: {visible} bright background pixels");
    }
    Ok(())
}

#[test]
fn variable_silhouettes_stay_inside_the_hexagon() -> Result<(), AvatarError> {
    // These identities put an ear tip and a moon nearest the sloping edge.
    for (kind, size, seed, id) in [
        (AvatarKind::Fox, 101, 42, b"frame".as_slice()),
        (AvatarKind::Planet, 68, 4, b"frame-sweep".as_slice()),
    ] {
        let render = |shape| {
            let style = AvatarStyle::new(kind, AvatarBackground::Transparent, shape);
            AvatarRequest::new(size, size, seed, id, style)?
                .prepare()?
                .render_rgba()
        };
        assert!(
            render(AvatarShape::Square)?.pixels() == render(AvatarShape::Hexagon)?.pixels(),
            "hexagon clipped {kind:?}"
        );
    }
    Ok(())
}

fn changed_pixels(a: &CanonicalRgbaImage, b: &CanonicalRgbaImage, difference: u8) -> usize {
    assert_eq!(a.dimensions(), b.dimensions());
    a.pixels()
        .as_chunks::<4>()
        .0
        .iter()
        .zip(b.pixels().as_chunks::<4>().0)
        .filter(|(a, b)| {
            a.iter()
                .zip(b.iter())
                .any(|(x, y)| x.abs_diff(*y) >= difference)
        })
        .count()
}

#[test]
fn identity_changes_are_visible_even_without_a_background() -> Result<(), AvatarError> {
    // Sample a cohort: individual identities are not guaranteed to be unique.
    for kind in AvatarKind::ALL {
        let render = |id: u32| {
            AvatarRequest::new(64, 64, 7, id.to_le_bytes(), base(kind))?
                .prepare()?
                .render_rgba()
        };
        let first = render(0)?;
        let mut largest = 0;
        for id in 1..16 {
            largest = largest.max(changed_pixels(&first, &render(id)?, 32));
        }
        assert!(largest >= 80, "{kind:?}: at most {largest} pixels changed");
    }
    Ok(())
}

#[test]
fn small_accessories_remain_visible_on_dark_backgrounds() -> Result<(), AvatarError> {
    for kind in faces() {
        for palette in AvatarPalette::ALL {
            let style = AvatarStyle::new(kind, AvatarBackground::Dark, AvatarShape::Square)
                .with_palette(palette);
            // The second sample includes the bear's darkest coat.
            for id in [b"landmarks".as_slice(), b"contrast"] {
                let render = |style| {
                    AvatarRequest::new(64, 64, 7, id, style)?
                        .prepare()?
                        .render_rgba()
                };
                let plain = render(style)?;
                for item in hashavatar::AvatarAccessory::ALL {
                    let dressed = render(style.with_accessory(item)?)?;
                    // A few barely changed edge pixels are not a visible accessory.
                    // On an opaque background each difference is an RGB change.
                    let changed = changed_pixels(&plain, &dressed, 50);
                    assert!(
                        changed >= 32,
                        "{kind:?} {palette:?} {item:?}: only {changed} pixels"
                    );
                }
            }
        }
    }
    Ok(())
}

// At 100px the public landmarks fall on whole coordinates. Inspect a patch
// around a landmark, not a single pixel that could be a pupil highlight.
fn region(
    image: &CanonicalRgbaImage,
    anchor: AvatarAnchorPoint,
    half_width: usize,
    half_height: usize,
) -> impl Iterator<Item = &[u8; 4]> {
    assert_eq!(image.dimensions(), (100, 100));
    let x = usize::from(anchor.x_basis_points()) / 100;
    let y = usize::from(anchor.y_basis_points()) / 100;
    image
        .pixels()
        .as_chunks::<4>()
        .0
        .as_chunks::<100>()
        .0
        .iter()
        .skip(y - half_height)
        .take(half_height * 2)
        .flat_map(move |row| row.iter().skip(x - half_width).take(half_width * 2))
}

#[test]
fn eyewear_tracks_the_eyes_and_the_uncovered_eye_can_wink() -> Result<(), AvatarError> {
    for kind in faces() {
        let style = base(kind);
        let prepared = prepare(style, 100, 100)?;
        let anchors = prepared
            .layout_report()
            .anchors()
            .ok_or(AvatarError::InvalidScene)?;
        let plain = prepared.render_rgba()?;
        let glasses = prepare(style.with_accessory(Glasses)?, 100, 100)?.render_rgba()?;
        for eye in [anchors.left_eye(), anchors.right_eye()] {
            assert!(
                region(&plain, eye, 4, 4).eq(region(&glasses, eye, 4, 4)),
                "{kind:?}: rim over pupil"
            );
            let changed = region(&plain, eye, 10, 10)
                .zip(region(&glasses, eye, 10, 10))
                .filter(|(a, b)| a != b)
                .count();
            assert!(changed >= 30, "{kind:?}: missing lens at {eye:?}");
        }

        let patched = style.with_accessory(Eyepatch)?;
        let patch = prepare(patched, 100, 100)?.render_rgba()?;
        let [red, green, blue] = prepared.resolved_style().color_roles().ink().channels();
        assert!(
            region(&patch, anchors.left_eye(), 2, 2).all(|p| *p == [red, green, blue, 255]),
            "{kind:?}: uncovered left eye"
        );
        let right = anchors.right_eye();
        assert!(
            region(&plain, right, 4, 4).eq(region(&patch, right, 4, 4)),
            "{kind:?}: strap over right eye"
        );
        let wink =
            prepare(patched.with_expression(AvatarExpression::Winking), 100, 100)?.render_rgba()?;
        assert!(
            region(&patch, right, 4, 4).ne(region(&wink, right, 4, 4)),
            "{kind:?}: wink hidden by patch"
        );
    }
    Ok(())
}

#[test]
fn neckwear_leaves_the_mouth_visible() -> Result<(), AvatarError> {
    for kind in faces() {
        for expression in AvatarExpression::ALL {
            let style = base(kind).with_expression(expression);
            let prepared = prepare(style, 100, 100)?;
            let mouth = prepared
                .layout_report()
                .anchors()
                .ok_or(AvatarError::InvalidScene)?
                .mouth();
            let plain = prepared.render_rgba()?;
            // The dog's extended tongue retracts to make room for a collar.
            // Its inked muzzle must stay put, like all other mouths.
            let retracts_tongue = kind == AvatarKind::Dog
                && matches!(
                    expression,
                    AvatarExpression::Default | AvatarExpression::Cool
                );
            let ink = prepared.resolved_style().color_roles().ink().channels();
            for item in [Bowtie, Scarf] {
                let dressed = prepare(style.with_accessory(item)?, 100, 100)?.render_rgba()?;
                let unchanged = region(&plain, mouth, 8, 5)
                    .zip(region(&dressed, mouth, 8, 5))
                    .all(|(a, b)| {
                        a == b || (retracts_tongue && !a.starts_with(&ink) && !b.starts_with(&ink))
                    });
                assert!(
                    unchanged,
                    "{kind:?} {expression:?}: mouth obscured by {item:?}"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn palettes_and_identity_affect_the_subject_without_a_background() -> Result<(), AvatarError> {
    for kind in AvatarKind::ALL {
        let mut palettes = HashSet::new();
        for palette in AvatarPalette::ALL {
            let style = base(kind).with_palette(palette);
            let first = prepare(style, 64, 64)?.render_rgba()?.pixel_digest()?;
            let second = AvatarRequest::new(64, 64, 7, b"second", style)?
                .prepare()?
                .render_rgba()?
                .pixel_digest()?;
            assert_ne!(first, second, "{kind:?} {palette:?}: identity ignored");
            assert!(
                palettes.insert(*first.as_bytes()),
                "{kind:?}: duplicate {palette:?}"
            );
        }
    }
    Ok(())
}

#[test]
fn non_square_images_center_the_same_subject_without_stretching() -> Result<(), AvatarError> {
    for kind in AvatarKind::ALL {
        let mut style = base(kind);
        if kind.capabilities().has_face_anchors() {
            style = style
                .with_expression(AvatarExpression::Happy)
                .with_accessories(AccessoryStack::from_slice(&[
                    Hat, Halo, Glasses, Headphones,
                ])?);
        }
        for size in [64_u32, 65] {
            let square = prepare(style, size, size)?.render_rgba()?;
            let wide = prepare(style, size + 64, size)?.render_rgba()?;
            let tall = prepare(style, size, size + 64)?.render_rgba()?;
            let row = size as usize * 4;
            let padding = [0; 32 * 4];
            let expected_wide = square
                .pixels()
                .chunks_exact(row)
                .flat_map(|line| padding.iter().chain(line).chain(&padding));
            assert!(expected_wide.eq(wide.pixels()), "wide {kind:?} at {size}");
            let blank = std::iter::repeat_n(&0, row * 32);
            assert!(
                blank
                    .clone()
                    .chain(square.pixels())
                    .chain(blank)
                    .eq(tall.pixels()),
                "tall {kind:?} at {size}"
            );
        }
    }
    Ok(())
}
