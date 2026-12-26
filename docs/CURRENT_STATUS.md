# Hashavatar 2.0.0

The six packages share a release version. See the [crate matrix](CRATE_VERSION_MATRIX.md)
for dependency boundaries and the [release plan](PLAN_TOWARDS_2.0.md) for
the outstanding approval process. This document describes the target API,
not a claim that the release is available on crates.io.

The exact checkout version is in [Cargo.toml](../Cargo.toml); publication
decisions are in [release-crates.toml](../release-crates.toml). The current
checkpoint requires final downstream website testing, external review, CI
and default CodeQL confirmation before stable promotion.

## Contracts

- [Frozen artwork](STABILITY.md#artwork-freeze), [catalog](CATALOG_CONTRACT.md)
  and [layered styles](LAYERED_STYLE_CONTRACT.md).
- [Canonical CPU rendering](CANONICAL_EXECUTION.md), [pixels](PIXEL_CONTRACT.md),
  [SVG](SVG_CONTRACT.md) and [cache keys](DIGEST_AND_DERIVATION_CONTRACT.md).
- [Caller storage](HEAPLESS_CONTRACT.md), [formats](FORMAT_CONTRACT.md),
  [AVIF](AVIF_ADMISSION.md), [schema](SCHEMA_CONTRACT.md) and
  [GPU execution](GPU_CONTRACT.md).
- [Migration](MIGRATION_2.0.md), [security controls](SECURITY_CONTROLS.md)
  and [failure behavior](FAILURE_CONTRACT.md).

## Verification

Development uses Rust 1.101.0, minimum Rust 1.90.0 and Cargo resolver 3.
See [verification](VERIFICATION.md) and the [review history](../security/pentest/README.md).
The previous implementation checkpoint passed external review and GitHub
checks. That evidence does not cover subsequent changes.
