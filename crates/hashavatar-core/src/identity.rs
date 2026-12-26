use crate::keys::{SanitizedSha512, update_component};
use sanitization::Secret;

use crate::{
    AvatarError, DEFAULT_STYLE_VERSION, DEFAULT_TENANT, IdentityCacheKey, IdentityComponent,
    MAX_IDENTITY_BYTES, MAX_NAMESPACE_COMPONENT_BYTES,
};

const IDENTITY_DOMAIN: &[u8] = b"hashavatar/identity/v2/sha512/v1";
const TRAIT_DOMAIN: &[u8] = b"hashavatar/trait/v2/sha512/v1";
/// Validated, domain-separated avatar identity.
///
/// The raw identifier and namespace are hashed during construction and are not
/// retained. Debug output is redacted and the digest is sanitized on drop.
#[must_use = "pass the identity to AvatarRequest::builder or AvatarRequest::from_identity"]
pub struct AvatarIdentity {
    digest: Secret<[u8; 64]>,
}

impl AvatarIdentity {
    /// Derives an identity in the default public namespace.
    pub fn new(input: impl AsRef<[u8]>) -> Result<Self, AvatarError> {
        Self::with_namespace(DEFAULT_TENANT, DEFAULT_STYLE_VERSION, input)
    }

    /// Derives an identity from bounded, length-prefixed namespace components.
    pub fn with_namespace(
        tenant: impl AsRef<[u8]>,
        style_version: impl AsRef<[u8]>,
        input: impl AsRef<[u8]>,
    ) -> Result<Self, AvatarError> {
        let tenant = tenant.as_ref();
        let style_version = style_version.as_ref();
        let input = input.as_ref();
        validate_component(IdentityComponent::Input, input, MAX_IDENTITY_BYTES)?;
        validate_component(
            IdentityComponent::Tenant,
            tenant,
            MAX_NAMESPACE_COMPONENT_BYTES,
        )?;
        validate_component(
            IdentityComponent::StyleVersion,
            style_version,
            MAX_NAMESPACE_COMPONENT_BYTES,
        )?;

        let mut hasher = SanitizedSha512::new();
        update_component(&mut hasher, IDENTITY_DOMAIN)?;
        update_component(&mut hasher, tenant)?;
        update_component(&mut hasher, style_version)?;
        update_component(&mut hasher, input)?;
        Ok(Self {
            digest: Secret::new(hasher.finalize()),
        })
    }

    /// Returns a public, correlatable, domain-separated identity cache key.
    pub fn cache_key(&self) -> Result<IdentityCacheKey, AvatarError> {
        crate::keys::identity_cache_key(self)
    }

    pub(crate) fn with_digest<R>(&self, inspect: impl FnOnce(&[u8; 64]) -> R) -> R {
        self.digest.with_secret(inspect)
    }
}

impl core::fmt::Debug for AvatarIdentity {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str("AvatarIdentity([REDACTED])")
    }
}

pub(crate) struct TraitDeriver<'a> {
    identity: &'a AvatarIdentity,
    style_seed: u64,
}

impl<'a> TraitDeriver<'a> {
    pub(crate) const fn new(identity: &'a AvatarIdentity, style_seed: u64) -> Self {
        Self {
            identity,
            style_seed,
        }
    }

    pub(crate) fn sample(&self, label: &[u8]) -> Result<u16, AvatarError> {
        self.sample_components(None, label)
    }

    pub(crate) fn sample_scoped(&self, scope: &[u8], label: &[u8]) -> Result<u16, AvatarError> {
        self.sample_components(Some(scope), label)
    }

    fn sample_components(&self, scope: Option<&[u8]>, label: &[u8]) -> Result<u16, AvatarError> {
        let seed = self.style_seed.to_le_bytes();
        let counter = 0_u32.to_le_bytes();
        let mut hasher = SanitizedSha512::new();
        update_component(&mut hasher, TRAIT_DOMAIN)?;
        self.identity
            .with_digest(|digest| update_component(&mut hasher, digest))?;
        update_component(&mut hasher, &seed)?;
        if let Some(scope) = scope {
            update_component(&mut hasher, scope)?;
        }
        update_component(&mut hasher, label)?;
        update_component(&mut hasher, &counter)?;
        let digest = Secret::new(hasher.finalize());
        digest.with_secret(|digest| {
            let first = digest.first().copied().ok_or(AvatarError::NumericRange)?;
            let second = digest.get(1).copied().ok_or(AvatarError::NumericRange)?;
            Ok(u16::from_le_bytes([first, second]))
        })
    }

    pub(crate) const fn identity(&self) -> &AvatarIdentity {
        self.identity
    }
}

fn validate_component(
    component: IdentityComponent,
    bytes: &[u8],
    maximum: usize,
) -> Result<(), AvatarError> {
    if bytes.len() <= maximum {
        Ok(())
    } else {
        Err(AvatarError::IdentityComponentTooLong { component, maximum })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_are_independent_and_stable() -> Result<(), AvatarError> {
        let identity = AvatarIdentity::with_namespace(b"public", b"v2-alpha2", b"alpha-cat")?;
        let deriver = TraitDeriver::new(&identity, 7);
        assert_eq!(deriver.sample(b"head-width"), deriver.sample(b"head-width"));
        assert_ne!(
            deriver.sample(b"head-width"),
            deriver.sample(b"head-height")
        );
        Ok(())
    }

    #[test]
    fn namespace_components_are_unambiguous() -> Result<(), AvatarError> {
        let a = AvatarIdentity::with_namespace(b"a\0b", b"c", b"id")?;
        let a = TraitDeriver::new(&a, 0);
        let b = AvatarIdentity::with_namespace(b"a", b"b\0c", b"id")?;
        let b = TraitDeriver::new(&b, 0);
        assert_ne!(a.sample(b"head-width"), b.sample(b"head-width"));
        Ok(())
    }
}
