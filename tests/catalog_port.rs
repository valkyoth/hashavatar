//! Exhaustive alpha.3 catalog and capability-manifest integration coverage.

use std::collections::BTreeSet;

use hashavatar::{
    AVATAR_FAMILY_CAPABILITIES, AvatarBackground, AvatarKind, AvatarRequest, AvatarShape,
    AvatarStyle, MAX_DIMENSION, MIN_DIMENSION, RgbaSurfaceMut,
};
use sanitization_crypto_interop::sha2::SanitizedSha512;

fn prepare(
    width: u32,
    height: u32,
    kind: AvatarKind,
    background: AvatarBackground,
    shape: AvatarShape,
) -> Result<hashavatar::PreparedAvatar, hashavatar::AvatarError> {
    let style = AvatarStyle::new(kind, background, shape);
    AvatarRequest::new(width, height, 7, b"catalog-port-fixture", style)
        .and_then(AvatarRequest::prepare)
}

#[test]
fn every_family_renders_distinct_raster_and_valid_svg() -> Result<(), hashavatar::AvatarError> {
    let mut digests = BTreeSet::new();
    for kind in AvatarKind::ALL {
        let prepared = prepare(96, 96, kind, AvatarBackground::Themed, AvatarShape::Square)?;
        let image = prepared.render_rgba()?;
        let digest = image.pixel_digest()?;
        assert!(
            digests.insert(*digest.as_bytes()),
            "duplicate family: {}",
            kind.as_str()
        );
        let svg = prepared.render_svg()?;
        assert!(
            roxmltree::Document::parse(&svg).is_ok(),
            "invalid SVG: {}",
            kind.as_str()
        );
        let report = prepared.scene_report();
        assert!(report.command_count() <= 64);
        assert!(report.path_count() <= 8);
    }
    assert_eq!(digests.len(), AvatarKind::ALL.len());
    Ok(())
}

#[test]
fn every_background_and_frame_combination_executes_one_scene() -> Result<(), hashavatar::AvatarError>
{
    for kind in AvatarKind::ALL {
        for background in AvatarBackground::ALL {
            for shape in AvatarShape::ALL {
                let prepared = prepare(64, 64, kind, background, shape)?;
                let image = prepared.render_rgba()?;
                let svg = prepared.render_svg()?;
                assert_eq!(image.dimensions(), (64, 64));
                assert!(roxmltree::Document::parse(&svg).is_ok());
            }
        }
    }
    Ok(())
}

#[test]
fn all_families_prepare_at_minimum_default_and_maximum_dimensions()
-> Result<(), hashavatar::AvatarError> {
    for kind in AvatarKind::ALL {
        for (width, height) in [
            (MIN_DIMENSION, MIN_DIMENSION),
            (256, 192),
            (MAX_DIMENSION, MAX_DIMENSION),
        ] {
            let prepared = prepare(
                width,
                height,
                kind,
                AvatarBackground::Themed,
                AvatarShape::Octagon,
            )?;
            assert_eq!((prepared.width(), prepared.height()), (width, height));
            assert_eq!(
                prepared.scene_report().rgba_bytes(),
                usize::try_from(width).unwrap_or_default()
                    * usize::try_from(height).unwrap_or_default()
                    * 4
            );
        }
    }
    Ok(())
}

#[test]
fn shaped_and_transparent_outputs_clear_outside_pixels() -> Result<(), hashavatar::AvatarError> {
    for shape in [
        AvatarShape::Circle,
        AvatarShape::Squircle,
        AvatarShape::Hexagon,
        AvatarShape::Octagon,
    ] {
        let prepared = prepare(
            64,
            64,
            AvatarKind::Rocket,
            AvatarBackground::Transparent,
            shape,
        )?;
        let image = prepared.render_rgba()?;
        for offset in [0, 63 * 4, 63 * 64 * 4, (64 * 64 - 1) * 4] {
            assert_eq!(
                image.pixels().get(offset..offset + 4),
                Some([0, 0, 0, 0].as_slice())
            );
        }
    }
    Ok(())
}

#[test]
fn transparent_render_clears_prior_caller_pixels() -> Result<(), hashavatar::AvatarError> {
    let prepared = prepare(
        64,
        64,
        AvatarKind::Ghost,
        AvatarBackground::Transparent,
        AvatarShape::Circle,
    )?;
    let mut storage = vec![0xa5_u8; 64 * 64 * 4];
    let mut surface = RgbaSurfaceMut::new(&mut storage, 64, 64, 64 * 4)?;
    prepared.render_into(&mut surface)?;
    assert_eq!(surface.as_bytes().get(..4), Some([0, 0, 0, 0].as_slice()));
    assert_eq!(
        surface.as_bytes().get((64 * 64 - 1) * 4..),
        Some([0, 0, 0, 0].as_slice())
    );
    Ok(())
}

#[test]
fn non_square_svg_uses_a_real_clip_path() -> Result<(), hashavatar::AvatarError> {
    for shape in [
        AvatarShape::Circle,
        AvatarShape::Squircle,
        AvatarShape::Hexagon,
        AvatarShape::Octagon,
    ] {
        let svg =
            prepare(64, 64, AvatarKind::Planet, AvatarBackground::Ocean, shape)?.render_svg()?;
        assert!(svg.contains("<clipPath"));
        assert!(svg.contains("clip-path=\"url(#hashavatar-clip-"));
        assert!(roxmltree::Document::parse(&svg).is_ok());
    }
    Ok(())
}

#[test]
fn capability_manifest_is_complete_and_ordered() {
    assert_eq!(AVATAR_FAMILY_CAPABILITIES.len(), AvatarKind::ALL.len());
    for (index, (expected, entry)) in AvatarKind::ALL
        .iter()
        .zip(AVATAR_FAMILY_CAPABILITIES)
        .enumerate()
    {
        assert_eq!(*expected, entry.kind());
        assert_eq!(
            expected.catalog_id(),
            u16::try_from(index).unwrap_or_default()
        );
        assert!(entry.capabilities().supports_backgrounds());
        assert!(entry.capabilities().supports_shapes());
    }
    for (index, background) in AvatarBackground::ALL.iter().enumerate() {
        assert_eq!(
            background.catalog_id(),
            u16::try_from(index).unwrap_or_default()
        );
    }
    for (index, shape) in AvatarShape::ALL.iter().enumerate() {
        assert_eq!(shape.catalog_id(), u16::try_from(index).unwrap_or_default());
    }
    assert!(!AvatarKind::Planet.capabilities().has_face_anchors());
    assert!(AvatarKind::Cat.capabilities().has_face_anchors());
}

#[test]
fn complete_catalog_has_a_stable_aggregate_pixel_fingerprint() -> Result<(), hashavatar::AvatarError>
{
    let mut aggregate = SanitizedSha512::new();
    let mut family_fingerprints = Vec::with_capacity(AvatarKind::ALL.len());
    for kind in AvatarKind::ALL {
        let prepared = prepare(64, 64, kind, AvatarBackground::Themed, AvatarShape::Square)?;
        let image = prepared.render_rgba()?;
        family_fingerprints.push(fnv1a64(image.pixels()));
        let digest = image.pixel_digest()?;
        aggregate.update(digest.as_bytes());
    }
    let aggregate = aggregate.finalize();
    let expected_family_fingerprints = [
        1_815_256_545_864_957_614,
        9_761_381_977_627_765_176,
        11_656_680_546_904_056_601,
        7_728_883_798_056_018_670,
        16_545_904_110_794_633_793,
        11_360_353_699_106_153_660,
        10_716_222_366_124_086_269,
        8_283_998_673_690_422_029,
        12_003_740_185_384_884_017,
        8_406_765_854_974_112_271,
        7_553_961_742_092_775_294,
        17_016_693_191_726_313_570,
        15_715_610_879_153_287_727,
        9_633_727_507_825_532_945,
        14_980_977_426_112_666_289,
        5_826_435_331_656_920_268,
        9_516_733_864_649_388_809,
        18_350_081_837_648_024_850,
        14_557_083_961_359_408_052,
        17_205_935_048_720_591_915,
        17_147_834_224_930_436_019,
        12_582_750_891_456_371_683,
        14_307_287_631_246_880_021,
        10_674_056_025_751_149_434,
        14_237_049_373_296_677_409,
        13_650_104_576_521_529_909,
        14_413_568_288_591_553_532,
        3_944_797_176_265_661_864,
        14_296_802_336_632_534_622,
        7_311_903_216_268_522_150,
        1_829_532_377_232_158_205,
    ];
    for ((kind, actual), expected) in AvatarKind::ALL
        .iter()
        .zip(family_fingerprints)
        .zip(expected_family_fingerprints)
    {
        assert_eq!(actual, expected, "visual fingerprint: {}", kind.as_str());
    }
    assert_eq!(
        aggregate,
        [
            162, 128, 111, 140, 136, 186, 31, 108, 184, 166, 127, 3, 244, 98, 64, 113, 140, 127,
            228, 207, 27, 78, 119, 8, 23, 146, 101, 176, 73, 241, 197, 94, 191, 141, 14, 101, 241,
            192, 29, 120, 110, 93, 246, 36, 210, 220, 240, 61, 76, 247, 70, 244, 110, 65, 15, 198,
            102, 147, 197, 221, 42, 115, 90, 83,
        ]
    );
    Ok(())
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}
