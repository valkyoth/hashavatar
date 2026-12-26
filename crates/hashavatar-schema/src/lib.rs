//! Versioned rendering inputs, independent of HTTP and output formats.
//!
//! The default profile uses `no_std + alloc`. Enable `serde` for JSON and
//! Serde, or `json-schema` for the standalone V1 schema.
//!
//! ```
//! use hashavatar_schema::{AvatarRequestDocumentV1, AvatarStyle};
//!
//! let doc = AvatarRequestDocumentV1::new(64, 64, 0, "example", AvatarStyle::default())?;
//! let prepared = doc.prepare()?;
//! assert_eq!(prepared.width(), 64);
//! # Ok::<(), hashavatar_schema::AvatarError>(())
//! ```

#![no_std]
#![forbid(unsafe_code)]

#[cfg(feature = "serde")]
extern crate alloc;

#[cfg(feature = "serde")]
mod wire;
#[cfg(feature = "serde")]
pub use wire::{JsonError, MAX_JSON_BYTES};

use core::fmt;
use hashavatar_core::{DEFAULT_STYLE_VERSION, DEFAULT_TENANT, IdentityComponent};
use sanitization::SecretString;

pub use hashavatar_core::{
    AccessoryStack, AvatarAccessory, AvatarBackground, AvatarError, AvatarExpression, AvatarKind,
    AvatarPalette, AvatarRequest, AvatarShape, AvatarStyle, MAX_ACCESSORY_LAYERS, MAX_DIMENSION,
    MAX_IDENTITY_BYTES, MAX_NAMESPACE_COMPONENT_BYTES, MIN_DIMENSION, PreparedAvatar,
    StyleResolutionPolicy,
};

/// Required integer document version.
pub const VERSION: u8 = 1;
/// Canonical catalog identifier required by V1.
pub const CATALOG_ID: &str = hashavatar_core::CATALOG_CONTRACT_ID;
/// Canonical renderer identifier required by V1.
pub const RENDER_ID: &str = hashavatar_core::RENDER_CONTRACT_ID;

/// Draft 2020-12 structural schema. The parser also enforces byte limits
/// and duplicate-key rejection. Core preparation checks layer compatibility.
#[cfg(feature = "json-schema")]
pub const JSON_SCHEMA_V1: &str = include_str!("../schema/request-v1.json");

struct Text<const N: usize>(SecretString);

impl<const N: usize> Text<N> {
    fn new(value: &str, component: IdentityComponent) -> Result<Self, AvatarError> {
        if value.len() > N {
            return Err(AvatarError::IdentityComponentTooLong {
                component,
                maximum: N,
            });
        }
        SecretString::try_from_secret_str_bounded(value, N)
            .map(Self)
            .map_err(|_| AvatarError::Allocation)
    }
}

/// A bounded V1 document. Text is preserved as UTF-8 without normalization.
///
/// Unlike an `AvatarRequest`, this value retains the identifier and namespaces
/// until dropped. Debug is redacted, but **serialization exports those values**.
/// Prefer a public pseudonym. Caller data and serializer buffers are not wiped.
///
/// Dimensions and text lengths are checked on construction. As with the core
/// API, layer conflicts are checked by [`Self::prepare`], not by parsing.
#[must_use = "convert the document to a request or prepare it"]
pub struct AvatarRequestDocumentV1 {
    width: u32,
    height: u32,
    style_seed: u64,
    tenant: Text<MAX_NAMESPACE_COMPONENT_BYTES>,
    style_version: Text<MAX_NAMESPACE_COMPONENT_BYTES>,
    identity: Text<MAX_IDENTITY_BYTES>,
    style: AvatarStyle,
}

impl AvatarRequestDocumentV1 {
    /// Uses the public core namespace. Both namespace fields are always
    /// explicit on the wire, even when constructed with this shortcut.
    pub fn new(
        width: u32,
        height: u32,
        style_seed: u64,
        identity: &str,
        style: AvatarStyle,
    ) -> Result<Self, AvatarError> {
        Self::with_namespace(
            width,
            height,
            style_seed,
            core::str::from_utf8(DEFAULT_TENANT).map_err(|_| AvatarError::InvalidScene)?,
            core::str::from_utf8(DEFAULT_STYLE_VERSION).map_err(|_| AvatarError::InvalidScene)?,
            identity,
            style,
        )
    }

    /// Creates a document using exact tenant, style-version and identity text.
    pub fn with_namespace(
        width: u32,
        height: u32,
        style_seed: u64,
        tenant: &str,
        style_version: &str,
        identity: &str,
        style: AvatarStyle,
    ) -> Result<Self, AvatarError> {
        Self::from_parts(
            width,
            height,
            style_seed,
            Text::new(tenant, IdentityComponent::Tenant)?,
            Text::new(style_version, IdentityComponent::StyleVersion)?,
            Text::new(identity, IdentityComponent::Input)?,
            style,
        )
    }

    fn from_parts(
        width: u32,
        height: u32,
        style_seed: u64,
        tenant: Text<MAX_NAMESPACE_COMPONENT_BYTES>,
        style_version: Text<MAX_NAMESPACE_COMPONENT_BYTES>,
        identity: Text<MAX_IDENTITY_BYTES>,
        style: AvatarStyle,
    ) -> Result<Self, AvatarError> {
        let dimensions = MIN_DIMENSION..=MAX_DIMENSION;
        if !dimensions.contains(&width) || !dimensions.contains(&height) {
            return Err(AvatarError::UnsupportedDimensions { width, height });
        }
        Ok(Self {
            width,
            height,
            style_seed,
            tenant,
            style_version,
            identity,
            style,
        })
    }

    /// Requested width and height in pixels.
    pub const fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Compares the exact namespace bytes with application-selected public
    /// values. This is not authentication or a constant-time secret comparison.
    pub fn matches_namespace(&self, tenant: &str, style_version: &str) -> bool {
        self.tenant
            .0
            .with_secret_bytes(|bytes| bytes == tenant.as_bytes())
            && self
                .style_version
                .0
                .with_secret_bytes(|bytes| bytes == style_version.as_bytes())
    }

    /// Requested style before core compatibility resolution.
    pub const fn style(&self) -> AvatarStyle {
        self.style
    }

    /// Full 64-bit style variant, represented as decimal text on the wire.
    pub const fn style_seed(&self) -> u64 {
        self.style_seed
    }

    /// Consumes the source text and delegates identity derivation to core.
    pub fn into_request(self) -> Result<AvatarRequest, AvatarError> {
        self.tenant.0.with_secret_bytes(|tenant| {
            self.style_version.0.with_secret_bytes(|version| {
                self.identity.0.with_secret_bytes(|identity| {
                    AvatarRequest::with_namespace(
                        self.width,
                        self.height,
                        self.style_seed,
                        tenant,
                        version,
                        identity,
                        self.style,
                    )
                })
            })
        })
    }

    /// Resolves layers and validates the scene with the canonical compiler.
    pub fn prepare(self) -> Result<PreparedAvatar, AvatarError> {
        self.into_request()?.prepare()
    }
}

impl TryFrom<AvatarRequestDocumentV1> for AvatarRequest {
    type Error = AvatarError;
    fn try_from(doc: AvatarRequestDocumentV1) -> Result<Self, Self::Error> {
        doc.into_request()
    }
}

impl fmt::Debug for AvatarRequestDocumentV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AvatarRequestDocumentV1")
            .field("dimensions", &self.dimensions())
            .finish_non_exhaustive()
    }
}
