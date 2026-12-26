use super::*;
use alloc::string::String;
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{self, MapAccess, SeqAccess, Visitor, value::MapAccessDeserializer},
    ser::{SerializeSeq, SerializeStruct},
};

/// Maximum raw JSON input size, including whitespace, before parsing.
pub const MAX_JSON_BYTES: usize = 12 * 1024;

/// JSON boundary errors never contain the source document or parser diagnostics.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum JsonError {
    /// Input exceeds [`MAX_JSON_BYTES`].
    TooLarge,
    /// Invalid JSON, unsupported contract or rejected document fields.
    InvalidDocument,
    /// Serialization failed.
    Serialization,
}

impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TooLarge => "request JSON exceeds the byte limit",
            Self::InvalidDocument => "invalid V1 avatar request document",
            Self::Serialization => "avatar request serialization failed",
        })
    }
}
impl core::error::Error for JsonError {}

impl AvatarRequestDocumentV1 {
    /// Parses one complete JSON object, rejecting unknown and duplicate fields.
    /// Use the original bounded bytes, not a previously parsed JSON value.
    pub fn from_json(input: &[u8]) -> Result<Self, JsonError> {
        if input.len() > MAX_JSON_BYTES {
            return Err(JsonError::TooLarge);
        }
        serde_json::from_slice(input).map_err(|_| JsonError::InvalidDocument)
    }

    /// Exports a compact JSON document **including identity and namespace text**.
    pub fn to_json(&self) -> Result<String, JsonError> {
        serde_json::to_string(self).map_err(|_| JsonError::Serialization)
    }
}

// Decode labels directly from the parser's string view. Never accept numerical
// enum indices, aliases, or strings coerced from other JSON types.
struct Parse<T>(fn(&str) -> Option<T>);

impl<'de, T> Visitor<'de> for Parse<T> {
    type Value = T;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a valid V1 string")
    }
    fn visit_str<E: de::Error>(self, value: &str) -> Result<T, E> {
        self.0(value).ok_or_else(|| E::custom("invalid V1 string"))
    }
}

struct Label<T>(T);

macro_rules! catalog_label {
    ($($ty:ty),+) => {$(
        impl<'de> Deserialize<'de> for Label<$ty> {
            fn deserialize<D:Deserializer<'de>>(d:D) -> Result<Self,D::Error> {
                d.deserialize_str(Parse(|s| <$ty>::ALL.into_iter().find(|item| item.as_str()==s).map(Self)))
            }
        }
    )+};
}
catalog_label!(
    AvatarKind,
    AvatarBackground,
    AvatarShape,
    AvatarPalette,
    AvatarExpression,
    AvatarAccessory
);

impl<'de, const N: usize> Deserialize<'de> for Text<N> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_str(Parse(|s| {
            SecretString::try_from_secret_str_bounded(s, N)
                .ok()
                .map(Self)
        }))
    }
}

impl<const N: usize> Serialize for Text<N> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.0
            .try_with_secret(|text| s.serialize_str(text))
            .map_err(|_| serde::ser::Error::custom("invalid request text"))?
    }
}

struct Accessories(AccessoryStack);

impl<'de> Deserialize<'de> for Accessories {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Stack;
        impl<'de> Visitor<'de> for Stack {
            type Value = Accessories;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a bounded array of accessory names")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Accessories, A::Error> {
                let mut stack = AccessoryStack::new();
                while let Some(Label(item)) = seq.next_element::<Label<AvatarAccessory>>()? {
                    stack.try_push(item).map_err(de::Error::custom)?;
                }
                Ok(Accessories(stack))
            }
        }
        d.deserialize_seq(Stack)
    }
}

impl Serialize for Accessories {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut seq = s.serialize_seq(Some(self.0.len()))?;
        for item in self.0.iter() {
            seq.serialize_element(item.as_str())?;
        }
        seq.end()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Explicit {
    palette: Label<AvatarPalette>,
    expression: Label<AvatarExpression>,
    accessories: Accessories,
}

enum Layers {
    Automatic,
    Explicit(Explicit),
}

impl<'de> Deserialize<'de> for Layers {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Selection;
        impl<'de> Visitor<'de> for Selection {
            type Value = Layers;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("automatic or an explicit layer object")
            }
            fn visit_str<E: de::Error>(self, s: &str) -> Result<Layers, E> {
                if s == "automatic" {
                    Ok(Layers::Automatic)
                } else {
                    Err(E::custom("unknown layer selection"))
                }
            }
            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Layers, A::Error> {
                Explicit::deserialize(MapAccessDeserializer::new(map)).map(Layers::Explicit)
            }
        }
        d.deserialize_any(Selection)
    }
}

struct StyleLayers(AvatarStyle);

impl Serialize for StyleLayers {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        if self.0.is_automatic() {
            return s.serialize_str("automatic");
        }
        let mut map = s.serialize_struct("Layers", 3)?;
        map.serialize_field("palette", self.0.palette().as_str())?;
        map.serialize_field("expression", self.0.expression().as_str())?;
        map.serialize_field("accessories", &Accessories(self.0.accessories()))?;
        map.end()
    }
}

fn catalog<'de, D: Deserializer<'de>>(d: D) -> Result<(), D::Error> {
    d.deserialize_str(Parse(|s| (s == CATALOG_ID).then_some(())))
}
fn renderer<'de, D: Deserializer<'de>>(d: D) -> Result<(), D::Error> {
    d.deserialize_str(Parse(|s| (s == RENDER_ID).then_some(())))
}
fn seed<'de, D: Deserializer<'de>>(d: D) -> Result<u64, D::Error> {
    d.deserialize_str(Parse(|s| {
        if s.len() > 20
            || (s.starts_with('0') && s.len() != 1)
            || !s.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        s.parse().ok()
    }))
}
fn policy<'de, D: Deserializer<'de>>(d: D) -> Result<StyleResolutionPolicy, D::Error> {
    d.deserialize_str(Parse(|s| match s {
        "strict" => Some(StyleResolutionPolicy::Strict),
        "automatic-fallback" => Some(StyleResolutionPolicy::AutomaticFallback),
        _ => None,
    }))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fields {
    version: u8,
    #[serde(rename = "catalog", deserialize_with = "catalog")]
    _catalog: (),
    #[serde(rename = "renderer", deserialize_with = "renderer")]
    _renderer: (),
    identity: Text<MAX_IDENTITY_BYTES>,
    tenant: Text<MAX_NAMESPACE_COMPONENT_BYTES>,
    style_version: Text<MAX_NAMESPACE_COMPONENT_BYTES>,
    width: u32,
    height: u32,
    #[serde(deserialize_with = "seed")]
    style_seed: u64,
    kind: Label<AvatarKind>,
    background: Label<AvatarBackground>,
    shape: Label<AvatarShape>,
    #[serde(deserialize_with = "policy")]
    policy: StyleResolutionPolicy,
    layers: Layers,
}

impl<'de> Deserialize<'de> for AvatarRequestDocumentV1 {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Document;
        impl<'de> Visitor<'de> for Document {
            type Value = AvatarRequestDocumentV1;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a V1 avatar request object")
            }
            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                let fields = Fields::deserialize(MapAccessDeserializer::new(map))?;
                if fields.version != VERSION {
                    return Err(de::Error::custom("unsupported request version"));
                }
                let (kind, background, shape) =
                    (fields.kind.0, fields.background.0, fields.shape.0);
                let style = match fields.layers {
                    Layers::Automatic => AvatarStyle::automatic(kind, background, shape),
                    Layers::Explicit(explicit) => AvatarStyle::new(kind, background, shape)
                        .with_palette(explicit.palette.0)
                        .with_expression(explicit.expression.0)
                        .with_accessories(explicit.accessories.0),
                }
                .with_resolution_policy(fields.policy);
                AvatarRequestDocumentV1::from_parts(
                    fields.width,
                    fields.height,
                    fields.style_seed,
                    fields.tenant,
                    fields.style_version,
                    fields.identity,
                    style,
                )
                .map_err(de::Error::custom)
            }
        }
        // Derived structs also accept positional sequences. V1 allows maps only.
        d.deserialize_map(Document)
    }
}

impl Serialize for AvatarRequestDocumentV1 {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_struct("AvatarRequestDocumentV1", 14)?;
        map.serialize_field("version", &VERSION)?;
        map.serialize_field("catalog", CATALOG_ID)?;
        map.serialize_field("renderer", RENDER_ID)?;
        map.serialize_field("identity", &self.identity)?;
        map.serialize_field("tenant", &self.tenant)?;
        map.serialize_field("style_version", &self.style_version)?;
        map.serialize_field("width", &self.width)?;
        map.serialize_field("height", &self.height)?;
        map.serialize_field(
            "style_seed",
            &alloc::string::ToString::to_string(&self.style_seed),
        )?;
        map.serialize_field("kind", self.style.kind().as_str())?;
        map.serialize_field("background", self.style.background().as_str())?;
        map.serialize_field("shape", self.style.shape().as_str())?;
        map.serialize_field(
            "policy",
            match self.style.resolution_policy() {
                StyleResolutionPolicy::Strict => "strict",
                StyleResolutionPolicy::AutomaticFallback => "automatic-fallback",
            },
        )?;
        map.serialize_field("layers", &StyleLayers(self.style))?;
        map.end()
    }
}
