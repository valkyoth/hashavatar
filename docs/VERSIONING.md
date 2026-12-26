# Versioning Policy

The facade and five companions share version 2.0.0. Apply compatible changes
to all packages in one coordinated release. A new major version is required
for breaking Rust API changes. Compare the checked [public API snapshots](api/),
defaults and feature graphs, and run the [verification suite](VERIFICATION.md).

## Distinct Contracts

- Preserve [catalog identifiers](CATALOG_CONTRACT.md), the default namespace
  and independent [derivation labels](DIGEST_AND_DERIVATION_CONTRACT.md).
- Preserve [canonical pixels](PIXEL_CONTRACT.md) and [SVG](SVG_CONTRACT.md)
  under the same render contract. Never update fingerprints just to pass CI.
  See the [artwork freeze](STABILITY.md#artwork-freeze).
- [Wire V1](SCHEMA_CONTRACT.md) and the [backend view](GPU_CONTRACT.md) are
  separately versioned. Do not silently reinterpret commands or request fields.
- Semantic format keys are not bitstream hashes. Use a build ID to distinguish
  codec changes. Metal and Vulkan outputs use separate noncanonical IDs.
- The [failure contract](FAILURE_CONTRACT.md) covers typed errors, partial
  writes and caller ownership. New code must respect caller-storage budgets.

[Release procedure](RELEASE.md) describes the package checks, release plan
and approval required for publication.
