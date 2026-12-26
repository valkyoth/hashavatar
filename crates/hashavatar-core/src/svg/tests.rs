use core::fmt::Write;

use super::*;
use crate::CatRequest;

#[cfg(feature = "alloc")]
#[test]
fn square_fragment_contains_overhanging_pattern_strokes() -> Result<(), AvatarError> {
    use crate::{AvatarBackground, AvatarKind, AvatarRequest, AvatarShape, AvatarStyle};

    let style = AvatarStyle::new(
        AvatarKind::Dog,
        AvatarBackground::Striped,
        AvatarShape::Square,
    );
    let avatar = AvatarRequest::new(120, 80, 7, b"stripe-review", style)?.prepare()?;
    let svg = avatar.render_svg_with(SvgOptions::fragment("tile")?)?;
    let doc = roxmltree::Document::parse(&svg).map_err(|_| AvatarError::InvalidScene)?;
    let viewport = doc
        .descendants()
        .find(|node| node.has_tag_name("clipPath") && node.attribute("id") == Some("tile-viewport"))
        .and_then(|node| node.first_element_child())
        .ok_or(AvatarError::InvalidScene)?;
    assert!(viewport.has_tag_name("rect"));
    assert_eq!(viewport.attribute("width"), Some("120"));
    assert_eq!(viewport.attribute("height"), Some("80"));
    let mut overhang = false;
    for line in doc.descendants().filter(|node| node.has_tag_name("line")) {
        overhang |= line.attribute("x1").is_some_and(|x| x.starts_with('-'));
        assert!(
            line.ancestors()
                .any(|node| node.attribute("clip-path") == Some("url(#tile-viewport)"))
        );
    }
    assert!(overhang);
    Ok(())
}

#[cfg(feature = "alloc")]
#[test]
fn document_and_fragment_are_well_formed() -> Result<(), AvatarError> {
    let prepared = CatRequest::new(128, 128, 0, b"svg-fixture")?.prepare()?;
    let document = prepared.render_svg_with(SvgOptions::document(
        "fixture",
        "Cat & owner",
        "A <deterministic> avatar",
    )?)?;
    assert!(roxmltree::Document::parse(&document).is_ok());
    assert_eq!(document.capacity(), document.len());
    assert!(document.contains("Cat &amp; owner"));
    assert!(document.contains("fill-opacity=\"0.1411764705882353\""));
    let fragment = prepared.render_svg_with(SvgOptions::fragment("fixture")?)?;
    assert!(roxmltree::Document::parse(&fragment).is_ok());
    assert_eq!(fragment.capacity(), fragment.len());
    assert!(fragment.starts_with("<g id=\"fixture-scene\">"));
    Ok(())
}

#[test]
fn invalid_prefix_is_rejected() {
    assert_eq!(
        SvgOptions::fragment("bad prefix"),
        Err(AvatarError::InvalidSvgOptions)
    );
}

#[test]
fn invalid_xml_control_character_is_rejected() {
    assert_eq!(
        SvgOptions::document("valid", "bad\u{1}", "description"),
        Err(AvatarError::InvalidSvgOptions)
    );
}

#[test]
fn failing_writer_reports_partial_output_contract() -> Result<(), AvatarError> {
    struct ShortWriter(usize);
    impl Write for ShortWriter {
        fn write_str(&mut self, value: &str) -> core::fmt::Result {
            if value.len() > self.0 {
                return Err(core::fmt::Error);
            }
            self.0 -= value.len();
            Ok(())
        }
    }
    let prepared = CatRequest::new(64, 64, 0, b"writer")?.prepare()?;
    assert_eq!(
        prepared.write_svg(&mut ShortWriter(32), SvgOptions::default()),
        Err(AvatarError::SvgWrite)
    );
    Ok(())
}
