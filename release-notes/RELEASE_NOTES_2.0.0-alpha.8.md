# Hashavatar 2.0.0-alpha.8

Source-only implementation checkpoint. No tag or crates.io publication.
The facade is `2.0.0-alpha.8`; direct companions are `0.1.0-alpha.8`.

## Optional lossless AVIF

- Enable `avif` on the facade or formats crate and pass
  `AvatarOutputFormat::Avif` to the existing owned or writer APIs.
  `all-formats` now enables all five codecs. WebP remains the only default.
- AVIF preserves straight-alpha RGBA8. Files are not guaranteed identical
  across provider builds. Existing artwork, render keys, V1 request documents
  and the four previous format contracts are unchanged.
- Exhaustive matches must handle the new format even when disabled. See
  [migration](../docs/MIGRATION_2.0.md) for feature selection.
- Check `FormatResourceBudget::for_avatar` before work. AVIF buffers the
  complete file and costs substantially more than WebP in local tests.
  [Measurements and limitations](../docs/AVIF_ADMISSION.md) include CPU,
  memory, dependency cost and cancellation behavior.
- Disabled owned requests now fail before allocating output. Invalid writer
  counts return an error. Tests cover writer failures, exact RGBA recovery,
  maximum dimensions and 10,075 round trips in the extended codec matrix.

Rust 1.90 remains the minimum; development uses Rust 1.101.0. External
validation is pending on the implementation commit.
