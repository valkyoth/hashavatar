# Versioning Policy

## Supported Lines

- `1.3.x` is the maintained published line on `release/1.3`.
- `2.0.0-alpha.x`, beta, and RC names identify implementation-stop commits;
  they are not Git tags or crates.io releases.
- Stable `2.0.0` will resume crates.io publication after its package and
  compatibility contracts are frozen.

## Deterministic Output

Within a stable major release, canonical output is intended to remain stable
for the complete documented identity, namespace, request, catalog, render, and
output contract. A patch or minor release must not silently change canonical
pixels or SVG unless a security/correctness fix requires it and the release
notes explicitly identify the change.

Prerelease APIs may change. The [artwork freeze](STABILITY.md#artwork-freeze)
preserves canonical pixels and SVG from the approved alpha.5 baseline through
stable 2.0.0. Callers should isolate trial caches from production.

## Alpha.1 Contract

Alpha.1 records deterministic evidence for one Cat scene:

- SHA-512 identity and label-separated trait vectors;
- checked Q16.16 geometry and command order;
- canonical safe-Rust CPU RGBA8 output;
- deterministic SVG from the same scene;
- identical debug/release pixel fingerprint for the pinned fixture.

This evidence detects drift but does not promise compatibility with alpha.2 or
stable 2.0. Scene structures and fixed-point representation remain private.

## Alpha.3 Contract

Alpha.3 records deterministic evidence for the complete existing family,
background, and frame catalog. Catalog IDs retain their 1.x ordering, while
pixels intentionally use the new 2.0 renderer. The complete aggregate pixel
fingerprint detects cross-family drift; it remains a prerelease KAT rather than
a stable compatibility promise.

## Alpha.4 Contract

Alpha.4 records deterministic evidence for typed layered composition. It
freezes prerelease accessory/palette/expression identifiers, fixed stack
capacity, canonical slot and z-band ordering, strict errors, automatic fallback
order, family anchor profiles, and complete decision reporting. Layer-free
alpha.3 KATs remain unchanged; layered pixels remain prerelease evidence rather
than a stable compatibility promise.

## Alpha.9 Backend V1

The opt-in [backend protocol](GPU_CONTRACT.md) versions drawing semantics
separately from private storage and the CPU render contract. Incompatible
changes, including new command variants, require a new protocol. GPU
preflight introduces no new pixel digest or asset key.

## Alpha.8 AVIF

AVIF appends catalog ID 4 without renumbering formats. The contract
`hashavatar/avif-lossless-gbr8-fast/v1` identifies lossless pixel semantics,
not the encoded bitstream. A settings change requires a new contract; a
provider/build change requires a fresh deployment build ID.

## Alpha.7 Rendering Documents

The [V1 contract](SCHEMA_CONTRACT.md) is independent of package SemVer.
The adapter preserves catalog, render and style IDs. Future fields or
changed interpretation require a distinct document version, not a silent
change to V1. HTTP and output codec selection remain outside the document.

## Alpha.6 Storage

The new caller-owned storage mode is a separate package, not a new artwork
or key domain. It must match the alpha.5 baseline. Slot representation and
byte sizes are target-dependent implementation details, not a stable ABI.

## Alpha.5 Contract

Alpha.5 records deterministic evidence for the prepared-request and
established-format boundaries. It adds owned redacted identities, resource
budgets, reusable RGBA storage, independent public key domains, and an isolated
format provider. The semantic WebP, PNG, JPEG, and GIF settings and alpha
behavior are named contracts; only WebP and PNG decode exactly to canonical
RGBA. Encoded byte identity across dependency builds is not promised unless an
application also binds an `EncoderBuildId` or hashes the final bytes.

The alpha.5 catalog review recalibrates the provisional alpha.4 anchors
and updates both layer-free and layered pixel baselines. The render contract
is now `hashavatar/render/v2-alpha5`, while catalog IDs, layer ordering,
the identity namespace and the pixel format retain their prior contracts.

These APIs, key domains, settings, and package boundaries remain prerelease
evidence and may change before stable 2.0 with explicit migration notes.

## Exact 1.x Output

Applications requiring exact 1.x output should pin `=1.3.1` or a later
maintenance patch from the 1.3 line. Main does not carry the old renderer. See
[MIGRATION_2.0.md](MIGRATION_2.0.md).

## Alpha.10 Native GPU

Metal uses `hashavatar/gpu/metal-wgsl-rgba8/v1` and Vulkan uses
`hashavatar/gpu/vulkan-wgsl-rgba8/v1`. Each identifies noncanonical
backend semantics, not an exact-pixel key. Changes to the
private shader layout do not change core V1, CPU keys or frozen artwork.
