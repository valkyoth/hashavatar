//! Cross-product checks for composed scenes. Run the long checks with
//! cargo test --release --test catalog_matrix -- --ignored --nocapture

use hashavatar::{
    AccessoryStack, AvatarAccessory, AvatarBackground, AvatarError, AvatarExpression, AvatarKind,
    AvatarPalette, AvatarRequest, AvatarShape, AvatarStyle, MAX_ACCESSORY_LAYERS, MAX_DIMENSION,
    MIN_DIMENSION, PreparedAvatar, StyleResolutionPolicy,
};
use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hasher};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

#[path = "catalog_matrix/freeze.rs"]
mod freeze;
#[path = "catalog_matrix/storage.rs"]
mod storage;

type Layers = (AvatarExpression, AccessoryStack);

// Generate multisets independently of the resolver. Include repeated requests
// because they are legal input to the fallback policy.
fn stacks(all_orders: bool) -> Result<Vec<AccessoryStack>, AvatarError> {
    fn visit(
        output: &mut Vec<AccessoryStack>,
        stack: AccessoryStack,
        start: usize,
        all_orders: bool,
    ) -> Result<(), AvatarError> {
        output.push(stack);
        if stack.len() < MAX_ACCESSORY_LAYERS {
            for (index, item) in AvatarAccessory::ALL.into_iter().enumerate().skip(start) {
                let mut next = stack;
                next.try_push(item)?;
                visit(output, next, if all_orders { 0 } else { index }, all_orders)?;
            }
        }
        Ok(())
    }
    let mut result = Vec::new();
    visit(&mut result, AccessoryStack::new(), 0, all_orders)?;
    assert_eq!(result.len(), if all_orders { 7_381 } else { 715 });
    Ok(result)
}

// Deliberately do not use slot(), slots_collide(), or the resolver here.
fn compatible(face: bool, (expression, stack): Layers) -> bool {
    use AvatarAccessory::*;
    if !face {
        return stack.is_empty() && expression == AvatarExpression::Default;
    }
    let mut zones = [false; 5];
    for item in stack.iter() {
        let occupied = match item {
            Halo => &mut zones[0],
            Hat | Crown | Horns => &mut zones[1],
            Headphones => &mut zones[2],
            Glasses | Eyepatch => &mut zones[3],
            Scarf | Bowtie => &mut zones[4],
        };
        if *occupied {
            return false;
        }
        *occupied = true;
    }
    expression != AvatarExpression::Cool || !zones[3]
}

fn combinations(stacks: &[AccessoryStack]) -> impl Iterator<Item = Layers> {
    AvatarExpression::ALL
        .into_iter()
        .flat_map(|expression| stacks.iter().copied().map(move |stack| (expression, stack)))
}

fn valid_layers() -> Result<Vec<Layers>, AvatarError> {
    let layers: Vec<_> = combinations(&stacks(false)?)
        .filter(|&layers| compatible(true, layers))
        .collect();
    assert_eq!(layers.len(), 972);
    Ok(layers)
}

fn prepare(style: AvatarStyle, width: u32, height: u32) -> Result<PreparedAvatar, AvatarError> {
    AvatarRequest::new(width, height, 7, b"catalog-matrix", style)?.prepare()
}

fn style_with(style: AvatarStyle, (expression, stack): Layers) -> AvatarStyle {
    style.with_expression(expression).with_accessories(stack)
}

#[test]
fn every_supported_layer_set_fits_the_scene_budget() -> Result<(), AvatarError> {
    let layers = valid_layers()?;
    let mut count = 0;
    for kind in AvatarKind::ALL {
        let base = AvatarStyle::new(kind, AvatarBackground::PolkaDot, AvatarShape::Squircle);
        let mut peak = (0, 0);
        for &set in &layers {
            if !compatible(kind.capabilities().has_face_anchors(), set) {
                continue;
            }
            let style = style_with(base, set);
            let scene = prepare(style, MAX_DIMENSION, MAX_DIMENSION)
                .inspect_err(|err| eprintln!("{kind:?} {set:?}: {err}"))?;
            assert_eq!(scene.resolved_style().expression(), set.0);
            assert_eq!(scene.resolved_style().accessories().len(), set.1.len());
            assert!(scene.scene_report().command_count() <= 64);
            assert!(scene.scene_report().path_count() <= 8);
            let report = scene.scene_report();
            peak.0 = peak.0.max(report.command_count());
            peak.1 = peak.1.max(report.path_count());
            storage::check_slots(style, &scene)?;
            count += 1;
        }
        assert_eq!(peak, hashavatar_heapless::family_capacity(kind), "{kind:?}");
    }
    assert_eq!(count, 19_451);
    Ok(())
}

#[test]
#[ignore = "all 1,830,488 ordered requests under both strict and fallback policies"]
fn every_layer_request_is_resolved_or_explicitly_rejected() -> Result<(), AvatarError> {
    let stacks = stacks(true)?;
    let mut accepted = 0;
    let mut count = 0;
    for kind in AvatarKind::ALL {
        let face = kind.capabilities().has_face_anchors();
        let base = AvatarStyle::new(kind, AvatarBackground::Checkerboard, AvatarShape::Hexagon);
        let mut outcomes = HashMap::new();
        for set in combinations(&stacks) {
            let style = style_with(base, set);
            let strict = prepare(style, MAX_DIMENSION, MIN_DIMENSION).map(|p| p.asset_key());
            let fallback = prepare(
                style.with_resolution_policy(StyleResolutionPolicy::AutomaticFallback),
                MAX_DIMENSION,
                MIN_DIMENSION,
            )?;
            let report = fallback.layout_report();
            let effective = fallback.resolved_style();
            assert_eq!(report.accessory_decision_count(), set.1.len());
            assert!(compatible(
                face,
                (effective.expression(), effective.accessories())
            ));
            let supported = compatible(face, set);
            if supported {
                assert_eq!(strict?, fallback.asset_key());
            } else {
                assert!(
                    matches!(
                        strict,
                        Err(AvatarError::UnsupportedAccessory { .. }
                            | AvatarError::UnsupportedExpression { .. }
                            | AvatarError::AccessorySlotConflict { .. }
                            | AvatarError::AccessoryCollision { .. }
                            | AvatarError::ExpressionCollision { .. })
                    ),
                    "{kind:?} {set:?}"
                );
            }
            // Group by input multiset, independently of the resolver's slot ordering.
            let mut items: Vec<_> = set.1.iter().map(|a| a.catalog_id()).collect();
            items.sort_unstable();
            let group = (set.0.catalog_id(), items);
            let outcome = (strict, report, fallback.asset_key());
            if let Some(previous) = outcomes.insert(group, outcome) {
                assert_eq!(outcome, previous, "{kind:?} {set:?}");
            } else if supported {
                accepted += 1;
            }
            count += 1;
        }
        assert_eq!(outcomes.len(), 715 * AvatarExpression::ALL.len());
    }
    assert_eq!(count, 1_830_488);
    assert_eq!(accepted, 19_451);
    Ok(())
}

fn render_group(
    base: AvatarStyle,
    layers: &[Layers],
    output: &mut freeze::Fingerprint,
) -> Result<usize, AvatarError> {
    let mut outputs = HashMap::new();
    let mut keys = HashSet::new();
    let mut workspace = hashavatar_heapless::Workspace::new();
    let mut bytes = [0; 64 * 64 * 4];
    let mut streamed = String::new();
    for &set in layers {
        if !compatible(base.kind().capabilities().has_face_anchors(), set) {
            continue;
        }
        let style = style_with(base, set);
        let prepared = prepare(style, MIN_DIMENSION, MIN_DIMENSION)
            .inspect_err(|err| eprintln!("{style:?}: {err}"))?;
        let image = prepared.render_rgba()?;
        assert_eq!(image.dimensions(), (MIN_DIMENSION, MIN_DIMENSION));
        assert!(image.pixels().iter().skip(3).step_by(4).any(|&a| a != 0));
        if base.shape() != AvatarShape::Square || base.background() == AvatarBackground::Transparent
        {
            assert_eq!(image.pixels().get(3), Some(&0));
        }
        let mut hash = DefaultHasher::new();
        hash.write(image.pixels());
        let previous = outputs.insert(hash.finish(), set);
        assert!(
            previous.is_none(),
            "identical pixels: {style:?} and {previous:?}"
        );
        assert!(
            keys.insert(prepared.asset_key()),
            "duplicate asset key: {style:?}"
        );
        let svg = prepared.render_svg()?;
        let request = AvatarRequest::new(64, 64, 7, b"catalog-matrix", style)?;
        let mut stored = workspace.prepare(&request)?;
        let (commands, paths) = hashavatar_heapless::family_capacity(base.kind());
        assert!(stored.scene_report().command_count() <= commands);
        assert!(stored.scene_report().path_count() <= paths);
        assert_eq!(stored.asset_key(), prepared.asset_key());
        assert!(
            stored.render_rgba_into(&mut bytes)? == image.pixels(),
            "{style:?}: RGBA mismatch"
        );
        streamed.clear();
        stored.write_svg(&mut streamed, hashavatar::SvgOptions::default())?;
        assert!(streamed == svg, "{style:?}: SVG mismatch");
        output.record(image.pixels());
        output.record(svg.as_bytes());
        assert!(
            roxmltree::Document::parse(&svg)
                .is_ok_and(|doc| doc.root_element().has_tag_name("svg")),
            "{style:?}"
        );
    }
    Ok(outputs.len())
}

#[test]
#[ignore = "render and parse all 7,585,890 canonical explicit styles at minimum size"]
fn every_explicit_style_renders_rgba_and_svg() -> Result<(), AvatarError> {
    let layers = valid_layers()?;
    let next = AtomicUsize::new(0);
    let total = AtomicUsize::new(0);
    let workers = thread::available_parallelism()
        .map_or(1, usize::from)
        .min(24);
    thread::scope(|scope| {
        let mut handles = Vec::new();
        for _ in 0..workers {
            handles.push(scope.spawn(|| {
                // One worker owns a whole family, so scheduling cannot
                // change the order of the bytes in its fingerprint.
                while let Some(&kind) = AvatarKind::ALL.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let mut output = freeze::Fingerprint::new();
                    let mut rendered = 0;
                    for palette in AvatarPalette::ALL {
                        for background in AvatarBackground::ALL {
                            for shape in AvatarShape::ALL {
                                let style =
                                    AvatarStyle::new(kind, background, shape).with_palette(palette);
                                rendered += render_group(style, &layers, &mut output)?;
                            }
                        }
                    }
                    output.verify(kind, freeze::EXPLICIT);
                    total.fetch_add(rendered, Ordering::Relaxed);
                    eprintln!("{kind:?}: {rendered} styles rendered");
                }
                Ok::<_, AvatarError>(())
            }));
        }
        for handle in handles {
            handle.join().map_err(|_| AvatarError::InvalidScene)??;
        }
        Ok::<_, AvatarError>(())
    })?;
    assert_eq!(total.load(Ordering::Relaxed), 7_585_890);
    Ok(())
}

// Flood-fill the alpha mask to catch detached brims, earpieces, or neckwear.
// Diagonal neighbors count as touching at small resolutions.
fn opaque_parts(image: &hashavatar::CanonicalRgbaImage) -> usize {
    let width = image.width() as usize;
    let height = image.height() as usize;
    let mut mask: Vec<_> = image
        .pixels()
        .iter()
        .skip(3)
        .step_by(4)
        .map(|&a| a != 0)
        .collect();
    let mut parts = 0;
    let mut todo = Vec::new();
    while let Some((first, bit)) = mask.iter_mut().enumerate().find(|(_, bit)| **bit) {
        *bit = false;
        parts += 1;
        todo.push(first);
        while let Some(index) = todo.pop() {
            let x = index % width;
            let y = index / width;
            for row in y.saturating_sub(1)..=(y + 1).min(height - 1) {
                for col in x.saturating_sub(1)..=(x + 1).min(width - 1) {
                    let neighbor = row * width + col;
                    if let Some(bit) = mask.get_mut(neighbor)
                        && std::mem::take(bit)
                    {
                        todo.push(neighbor);
                    }
                }
            }
        }
    }
    parts
}

#[test]
#[ignore = "check frame clipping and detached accessories for every valid layer set"]
fn transparent_subjects_fit_the_frame() -> Result<(), AvatarError> {
    let layers = valid_layers()?;
    for kind in AvatarKind::ALL {
        let face = kind.capabilities().has_face_anchors();
        for &set in layers.iter().filter(|&&set| compatible(face, set)) {
            let style = |shape| {
                style_with(
                    AvatarStyle::new(kind, AvatarBackground::Transparent, shape),
                    set,
                )
            };
            for (size, seed) in [(64, 7), (101, 42)] {
                let render = |shape| {
                    AvatarRequest::new(size, size, seed, b"frame", style(shape))?
                        .prepare()?
                        .render_rgba()
                };
                let subject = render(AvatarShape::Square)?;
                if face {
                    let halo = set.1.iter().any(|a| a == AvatarAccessory::Halo);
                    assert_eq!(
                        opaque_parts(&subject),
                        1 + usize::from(halo),
                        "detached layer or obscured halo: {kind:?} {set:?} at {size}"
                    );
                }
                for frame in AvatarShape::ALL {
                    if frame == AvatarShape::Square {
                        continue;
                    }
                    assert!(
                        subject.pixels() == render(frame)?.pixels(),
                        "{frame:?} clips {kind:?} {set:?} at {size}"
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "render all families at maximum and extreme aspect ratios"]
fn extreme_sizes_render_on_dirty_padded_surfaces() -> Result<(), AvatarError> {
    for kind in AvatarKind::ALL {
        let style = AvatarStyle::automatic(kind, AvatarBackground::Striped, AvatarShape::Hexagon);
        for (width, height) in [
            (MAX_DIMENSION, MAX_DIMENSION),
            (MIN_DIMENSION, MAX_DIMENSION),
            (MAX_DIMENSION, MIN_DIMENSION),
        ] {
            let prepared = prepare(style, width, height)?;
            let digest = prepared.render_rgba()?.pixel_digest()?;
            let stride = width as usize * 4 + 19;
            let mut bytes = vec![0xAA; stride * height as usize];
            let mut surface = hashavatar::RgbaSurfaceMut::new(&mut bytes, width, height, stride)?;
            prepared.render_into(&mut surface)?;
            assert_eq!(surface.pixel_digest()?, digest, "{kind:?} {width}x{height}");
            for row in bytes.chunks_exact(stride) {
                assert!(row.ends_with(&[0xAA; 19]));
            }
            bytes.fill(0xAA);
            let request = AvatarRequest::new(width, height, 7, b"catalog-matrix", style)?;
            let mut surface = hashavatar::RgbaSurfaceMut::new(&mut bytes, width, height, stride)?;
            hashavatar_heapless::Workspace::new().render_into(&request, &mut surface)?;
            assert_eq!(surface.pixel_digest()?, digest, "{kind:?} {width}x{height}");
            assert!(
                bytes
                    .chunks_exact(stride)
                    .all(|row| row.ends_with(&[0xAA; 19]))
            );
            assert!(roxmltree::Document::parse(&prepared.render_svg()?).is_ok());
        }
    }
    Ok(())
}

#[test]
#[ignore = "replay 64 automatically selected styles per family as explicit requests"]
fn automatic_styles_render_their_reported_choices() -> Result<(), AvatarError> {
    for kind in AvatarKind::ALL {
        for seed in 0..64_u64 {
            let input = seed.to_le_bytes();
            let style =
                AvatarStyle::automatic(kind, AvatarBackground::Starry, AvatarShape::Octagon);
            let request = |style| AvatarRequest::new(73, 117, seed, input, style)?.prepare();
            let automatic = request(style)?;
            let effective = automatic.resolved_style();
            let explicit = request(
                AvatarStyle::new(kind, style.background(), style.shape())
                    .with_palette(effective.palette())
                    .with_expression(effective.expression())
                    .with_accessories(effective.accessories()),
            )?;
            assert_eq!(automatic.asset_key(), explicit.asset_key());
            assert!(
                automatic.render_rgba()?.pixels() == explicit.render_rgba()?.pixels(),
                "{kind:?} {seed}"
            );
            assert_eq!(automatic.render_svg()?, explicit.render_svg()?);
        }
    }
    Ok(())
}
