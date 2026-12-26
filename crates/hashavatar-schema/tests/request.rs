//! Typed document tests also run without any serialization features.
use hashavatar_schema::*;

#[test]
fn direct_and_document_preparation_match() -> Result<(), AvatarError> {
    for kind in AvatarKind::ALL {
        let style = AvatarStyle::automatic(kind, AvatarBackground::PolkaDot, AvatarShape::Squircle);
        let document = AvatarRequestDocumentV1::new(73, 91, 42, "fixture", style)?;
        assert_eq!(document.dimensions(), (73, 91));
        assert_eq!(document.style(), style);
        assert!(document.style().is_automatic());
        let request = AvatarRequest::try_from(document)?;
        let prepared = request.prepare()?;
        let direct = AvatarRequest::new(73, 91, 42, "fixture", style)?.prepare()?;
        assert_eq!(prepared.asset_key(), direct.asset_key());
        assert_eq!(prepared.layout_report(), direct.layout_report());
        let mut a = [0u8; 73 * 91 * 4];
        let mut b = [0u8; 73 * 91 * 4];
        prepared.render_into(&mut hashavatar_core::RgbaSurfaceMut::new(
            &mut a,
            73,
            91,
            73 * 4,
        )?)?;
        direct.render_into(&mut hashavatar_core::RgbaSurfaceMut::new(
            &mut b,
            73,
            91,
            73 * 4,
        )?)?;
        assert!(a == b);
    }
    Ok(())
}

#[test]
fn dimensions_and_text_are_bounded_and_debug_is_redacted() -> Result<(), AvatarError> {
    let style = AvatarStyle::default();
    let make = |w, h, t: &str, v: &str, id: &str| {
        AvatarRequestDocumentV1::with_namespace(w, h, 0, t, v, id, style)
    };
    let doc = make(
        64,
        2048,
        "private-tenant",
        "private-version",
        "private-input",
    )?;
    assert!(!format!("{doc:?}").contains("private"));
    for (w, h) in [(0, 64), (64, 63), (2049, 64), (64, u32::MAX)] {
        assert_eq!(
            make(w, h, "", "", "").err(),
            Some(AvatarError::UnsupportedDimensions {
                width: w,
                height: h
            })
        );
    }
    let long = "a".repeat(129);
    for result in [
        make(64, 64, &long, "", ""),
        make(64, 64, "", &long, ""),
        make(64, 64, "", "", "a".repeat(1025).as_str()),
    ] {
        assert!(matches!(
            result,
            Err(AvatarError::IdentityComponentTooLong { .. })
        ));
    }
    let id = "\0e\u{301}";
    let doc = make(64, 64, "a\0", "b", id)?;
    let direct = AvatarRequest::with_namespace(64, 64, 0, "a\0", "b", id, style)?.prepare()?;
    assert_eq!(doc.prepare()?.asset_key(), direct.asset_key());
    Ok(())
}
