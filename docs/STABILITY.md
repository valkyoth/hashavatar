# Stability Policy

## Hashavatar 2.0.0

The six packages share a public version. Compare [API snapshots](api/)
and the feature graph before accepting a change. The contracts include:

- checked request bounds and typed failures;
- stateless label-separated trait derivation;
- private fixed-point scene representation;
- one scene used by canonical CPU RGBA8 and SVG output;
- frozen catalog IDs and explicit family capability declarations;
- bounded accessory capacity, typed slots, canonical ordering, and reported
  strict/automatic compatibility decisions;
- integer palette roles and per-family integer anchor profiles;
- deterministic output within the same source revision and contract labels;
- owned identities that retain no raw identifier or namespace components;
- explicit public identity, canonical asset, semantic encoded, and
  deployment-build key domains;
- lossless WebP by default with explicit PNG, JPEG, GIF, AVIF, and all-format
  features isolated outside the portable core;
- typed writer and allocation failures with documented partial-output rules;
- no exposure of raw identity digests or scene internals.

## Artwork Freeze

The approved 2.0 artwork is the renderer at `46be99e`
(identified by `RENDER_CONTRACT_ID`). For this release, do not add, replace,
or restyle subjects, backgrounds, frames, palettes, expressions or accessories.
Keep identity-derived variation, default and automatic choices, landmarks,
layer placement and order unchanged.

Technical work may change how rendering is implemented, not what the same
request produces. Preserve canonical RGBA8 bytes and deterministic SVG
documents and fragments. Caller-storage rendering must match canonical CPU
pixels. Codec bitstreams, browser antialiasing and the optional GPU backend
have separate contracts; they must not redefine the reference artwork.

Treat a changed [catalog fingerprint](CATALOG_CONTRACT.md#verification)
as a regression. Do not refresh fixtures to make a test pass. A necessary
correctness or security exception requires explicit maintainer approval,
before/after review, a regression test, and documented render-contract,
cache migration and release-note decisions. Defer aesthetic changes and
new art until after 2.0.0.
