//! V1 admission, versioning, conversion and wire snapshot checks.
#![cfg(feature = "serde")]

use hashavatar_schema::*;
use serde_json::{Value, json};

const EXAMPLE: &[u8] = include_bytes!("../schema/example-v1.json");
type TestResult = Result<(), Box<dyn std::error::Error>>;

fn reject(input: &[u8]) {
    assert_eq!(
        AvatarRequestDocumentV1::from_json(input).err(),
        Some(JsonError::InvalidDocument)
    );
}

#[test]
fn example_is_the_frozen_encoding() -> TestResult {
    let doc = AvatarRequestDocumentV1::from_json(EXAMPLE)?;
    assert_eq!(doc.style_seed(), u64::MAX);
    assert_eq!(doc.dimensions(), (64, 80));
    assert!(!doc.style().is_automatic());
    assert_eq!(
        doc.to_json()?,
        r#"{"version":1,"catalog":"hashavatar/catalog/v2-alpha4","renderer":"hashavatar/render/v2-alpha5","identity":"public-user","tenant":"public","style_version":"v2-alpha3","width":64,"height":80,"style_seed":"18446744073709551615","kind":"robot","background":"ocean","shape":"circle","policy":"strict","layers":{"palette":"neon-mint","expression":"happy","accessories":["hat","glasses"]}}"#
    );
    let style = AvatarStyle::new(
        AvatarKind::Robot,
        AvatarBackground::Ocean,
        AvatarShape::Circle,
    )
    .with_palette(AvatarPalette::NeonMint)
    .with_expression(AvatarExpression::Happy)
    .with_accessories(AccessoryStack::from_slice(&[
        AvatarAccessory::Hat,
        AvatarAccessory::Glasses,
    ])?);
    let direct = AvatarRequest::new(64, 80, u64::MAX, "public-user", style)?.prepare()?;
    assert_eq!(doc.prepare()?.asset_key(), direct.asset_key());
    Ok(())
}

#[test]
fn explicit_stack_and_namespace_survive_serialization() -> TestResult {
    use AvatarAccessory::*;
    let style = AvatarStyle::default().with_accessories(AccessoryStack::from_slice(&[
        Glasses, Hat, Halo, Headphones,
    ])?);
    let doc =
        AvatarRequestDocumentV1::with_namespace(64, 80, 1, "Site\0a", "e\u{301}", "user", style)?;
    let encoded = doc.to_json()?;
    let parsed = AvatarRequestDocumentV1::from_json(encoded.as_bytes())?;
    assert!(parsed.matches_namespace("Site\0a", "e\u{301}"));
    assert!(!parsed.matches_namespace("site\0a", "e\u{301}"));
    assert!(!parsed.matches_namespace("Site", "\0ae\u{301}"));
    assert!(!parsed.matches_namespace("Site\0a", "\u{e9}"));
    assert_eq!(parsed.style(), style);
    assert_eq!(parsed.prepare()?.asset_key(), doc.prepare()?.asset_key());
    Ok(())
}

#[test]
fn all_fields_required_and_positional_or_unknown_fields_rejected() -> TestResult {
    let example: Value = serde_json::from_slice(EXAMPLE)?;
    for pointer in ["", "/layers"] {
        let map = example
            .pointer(pointer)
            .and_then(Value::as_object)
            .ok_or("missing object")?;
        for key in map.keys() {
            let mut changed = example.clone();
            changed
                .pointer_mut(pointer)
                .and_then(Value::as_object_mut)
                .ok_or("missing object")?
                .remove(key);
            reject(&serde_json::to_vec(&changed)?);
        }
        let mut extra = example.clone();
        extra
            .pointer_mut(pointer)
            .and_then(Value::as_object_mut)
            .ok_or("missing object")?
            .insert("format".into(), json!("webp"));
        reject(&serde_json::to_vec(&extra)?);
    }
    for (field, values) in [
        (
            "width",
            vec![json!(63), json!(2049), json!("64"), json!(64.0)],
        ),
        ("height", vec![json!(-1), json!(2049), json!(null)]),
        ("version", vec![json!(2), json!("1"), json!(1.0)]),
        ("catalog", vec![json!("next")]),
        ("renderer", vec![json!("hashavatar/render/v2-alpha7")]),
        (
            "style_seed",
            vec![
                json!(7),
                json!("01"),
                json!("+1"),
                json!("18446744073709551616"),
                json!(""),
                json!("-1"),
            ],
        ),
        (
            "kind",
            vec![json!("Robot"), json!(0), json!(" robot"), json!("unknown")],
        ),
        ("background", vec![json!("polka_dot")]),
        ("shape", vec![json!("hex")]),
        ("policy", vec![json!("fallback")]),
        (
            "layers",
            vec![
                json!("auto"),
                json!(null),
                json!(["default", "default", []]),
            ],
        ),
        ("layers/palette", vec![json!("blue")]),
        ("layers/expression", vec![json!("sad")]),
        (
            "layers/accessories",
            vec![json!(["wings"]), json!("hat"), json!(vec!["hat"; 5])],
        ),
        ("identity", vec![json!(false), json!("a".repeat(1025))]),
        ("tenant", vec![json!("\u{e9}".repeat(65))]),
        ("style_version", vec![json!("a".repeat(129))]),
    ] {
        for value in values {
            let mut changed = example.clone();
            *changed
                .pointer_mut(&format!("/{field}"))
                .ok_or("missing value")? = value;
            reject(&serde_json::to_vec(&changed)?);
        }
    }
    Ok(())
}

#[test]
fn original_bytes_reject_duplicate_keys_and_invalid_documents() -> TestResult {
    let raw = AvatarRequestDocumentV1::from_json(EXAMPLE)?.to_json()?;
    for (key, duplicate) in [
        (r#""width":"#, r#""width":64,"width":"#),
        (r#""identity":"#, r#""id\u0065ntity":"other","identity":"#),
        (r#""layers":"#, r#""layers":"automatic","layers":"#),
        (r#""accessories":"#, r#""accessories":[],"accessories":"#),
    ] {
        let changed = raw.replace(key, duplicate);
        assert_ne!(raw, changed);
        reject(changed.as_bytes());
    }
    for input in [
        b"".as_slice(),
        b"[]",
        b"null",
        b"{",
        b"\xff",
        format!("{raw}{{}}").as_bytes(),
    ] {
        reject(input);
    }
    let mut padded = raw.into_bytes();
    padded.resize(MAX_JSON_BYTES, b' ');
    assert!(AvatarRequestDocumentV1::from_json(&padded).is_ok());
    padded.push(b' ');
    assert_eq!(
        AvatarRequestDocumentV1::from_json(&padded).err(),
        Some(JsonError::TooLarge)
    );
    Ok(())
}

#[test]
fn round_trip_maximum_text_and_automatic_policies() -> TestResult {
    let namespace = "\0".repeat(128);
    let identity = "\0".repeat(1024);
    for kind in AvatarKind::ALL {
        for policy in [
            StyleResolutionPolicy::Strict,
            StyleResolutionPolicy::AutomaticFallback,
        ] {
            let style =
                AvatarStyle::automatic(kind, AvatarBackground::Transparent, AvatarShape::Hexagon)
                    .with_resolution_policy(policy);
            let doc = AvatarRequestDocumentV1::with_namespace(
                2048, 2048, 0, &namespace, &namespace, &identity, style,
            )?;
            let json = doc.to_json()?;
            assert!(json.len() <= MAX_JSON_BYTES);
            let parsed = AvatarRequestDocumentV1::from_json(json.as_bytes())?;
            assert_eq!(parsed.style(), style);
            assert_eq!(parsed.to_json()?, json);
            assert_eq!(
                parsed.prepare().map(|p| p.asset_key()),
                doc.prepare().map(|p| p.asset_key())
            );
        }
    }
    Ok(())
}

#[test]
fn incompatibilities_use_core_policy_without_silent_fallback() -> TestResult {
    for style in [
        AvatarStyle::new(
            AvatarKind::Paws,
            AvatarBackground::White,
            AvatarShape::Square,
        )
        .with_accessory(AvatarAccessory::Eyepatch)?,
        AvatarStyle::default()
            .with_accessory(AvatarAccessory::Hat)?
            .with_accessory(AvatarAccessory::Crown)?,
        AvatarStyle::default()
            .with_expression(AvatarExpression::Cool)
            .with_accessory(AvatarAccessory::Glasses)?,
    ] {
        for policy in [
            StyleResolutionPolicy::Strict,
            StyleResolutionPolicy::AutomaticFallback,
        ] {
            let style = style.with_resolution_policy(policy);
            let doc = AvatarRequestDocumentV1::new(64, 64, 3, "user", style)?;
            let parsed = AvatarRequestDocumentV1::from_json(doc.to_json()?.as_bytes())?;
            let result = parsed.prepare().map(|p| p.layout_report());
            let expected = AvatarRequest::new(64, 64, 3, "user", style)?
                .prepare()
                .map(|p| p.layout_report());
            assert_eq!(result, expected);
            assert_eq!(result.is_err(), policy == StyleResolutionPolicy::Strict);
        }
    }
    Ok(())
}

#[cfg(feature = "json-schema")]
#[test]
fn schema_snapshot_tracks_every_catalog_and_limit() -> TestResult {
    let schema: Value = serde_json::from_str(JSON_SCHEMA_V1)?;
    let prop = schema.get("properties").ok_or("schema")?;
    let layers = prop.pointer("/layers/oneOf/1/properties").ok_or("layers")?;
    macro_rules! labels {
        ($object:ident,$label:literal,$ty:ty) => {
            assert_eq!(
                $object.pointer(concat!("/", $label, "/enum")),
                Some(&json!(<$ty>::ALL.map(|v| v.as_str())))
            );
        };
    }
    labels!(prop, "kind", AvatarKind);
    labels!(prop, "shape", AvatarShape);
    labels!(prop, "background", AvatarBackground);
    labels!(layers, "expression", AvatarExpression);
    labels!(layers, "palette", AvatarPalette);
    labels!(layers, "accessories/items", AvatarAccessory);
    assert_eq!(
        layers.pointer("/accessories/maxItems"),
        Some(&json!(MAX_ACCESSORY_LAYERS))
    );
    assert_eq!(prop.pointer("/version/const"), Some(&json!(VERSION)));
    assert_eq!(prop.pointer("/catalog/const"), Some(&json!(CATALOG_ID)));
    assert_eq!(prop.pointer("/renderer/const"), Some(&json!(RENDER_ID)));
    assert_eq!(
        prop.pointer("/identity/maxLength"),
        Some(&json!(MAX_IDENTITY_BYTES))
    );
    for key in ["tenant", "style_version"] {
        assert_eq!(
            prop.pointer(&format!("/{key}/maxLength")),
            Some(&json!(MAX_NAMESPACE_COMPONENT_BYTES))
        );
    }
    for key in ["width", "height"] {
        assert_eq!(
            prop.pointer(&format!("/{key}/minimum")),
            Some(&json!(MIN_DIMENSION))
        );
        assert_eq!(
            prop.pointer(&format!("/{key}/maximum")),
            Some(&json!(MAX_DIMENSION))
        );
    }
    for object in [&schema, prop.pointer("/layers/oneOf/1").ok_or("layers")?] {
        assert_eq!(object.get("additionalProperties"), Some(&json!(false)));
        let keys = object
            .get("properties")
            .and_then(Value::as_object)
            .ok_or("properties")?;
        let required = object
            .get("required")
            .and_then(Value::as_array)
            .ok_or("required")?;
        assert_eq!(required.len(), keys.len());
        assert!(keys.keys().all(|k| required.contains(&json!(k))));
    }
    Ok(())
}
