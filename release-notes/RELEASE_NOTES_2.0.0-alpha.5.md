# hashavatar 2.0.0-alpha.5

`2.0.0-alpha.5` is a source-only implementation-stop milestone. It is not
tagged or published to crates.io, and its API, keys, and pixels remain
prerelease.

## Prepared Request Boundary

- Adds owned, redacted `AvatarIdentity` construction that retains no raw input.
- Adds the recommended `AvatarRequestBuilder` while retaining direct request
  convenience constructors.
- Adds `ResourceBudget`, `ReusableRgbaBuffer`, `IdentityCacheKey`,
  `AvatarAssetKey`, `CatalogVersion`, and `RenderContractId`.
- Renames the primary typed error to `AvatarError`; `CatError` remains a
  transitional alias for the vertical-slice API.

## Established Formats

- Adds the isolated `hashavatar-formats` package.
- Enables lossless WebP by default and admits explicit PNG, JPEG, and GIF
  features plus `all-formats`.
- Adds allocating and writer APIs, reusable RGBA scratch, typed format errors,
  exact alpha capability metadata, semantic encoded keys, and caller-bound
  build keys.
- Freezes image-rs 0.25.10 settings for lossless WebP, best/adaptive PNG,
  quality-92 JPEG over white, and speed-1 single-frame GIF.

## Catalog And Rendering

- Corrects the initial catalog port after the first deployed 1.3-versus-2.0
  website review exposed generic palettes and over-simplified family geometry.
- Restores family-aware default colors, light themed gradients,
  and the defining geometry needed to recognize all 31 existing subjects.
- Intentionally rebases prerelease canonical pixels while preserving frozen
  catalog IDs and stateless derivation. Alpha.4 layer identifiers and ordering
  remain stable, while its provisional anchors are deliberately recalibrated.
- Adds ordered per-family pixel fingerprints alongside the aggregate catalog
  KAT, so failures identify the affected family directly.
- Applies a second family-by-family visual pass after downstream testing found
  that several subjects still used generic geometry and alpha.4 face anchors
  no longer matched the rebuilt artwork.
- Restores recognizable animal and creature details, including canine muzzle
  features, slime drips, bird crest feathers, monster limbs, rounded octopus
  tentacles, and a more clearly draconic silhouette.
- Rebuilds all accessory geometry around calibrated canonical anchors. Glasses,
  hats, headphones, crowns, bowties, eyepatches, scarves, halos, and horns now
  target their intended anatomical regions across every face-capable family.
- Makes expressions replace the affected default eyes or mouth instead of
  painting duplicate features, and adds a layered-corpus KAT plus fixed-path
  accessory and expression review sheets.
- Restores Fox's compact central muzzle and split smile, gives Wizard a visible
  foreground mouth, and makes Grumpy and Surprised read clearly through angled
  brows, a frown, and a filled open mouth.
- Uses the same centered, short-side coordinates for all 31 subjects and
  their layers. Eyepatches leave the other eye visible, winks move to that
  eye, and neckwear stays below the mouth. The default palette uses three
  characteristic tones per family. Named palettes retain identity variation
  even on transparent backgrounds.
- Fixes valid four-accessory Fox scenes exceeding the eight-path budget,
  indistinguishable expressions, and frame edges clipping small details.
- Keeps circular backgrounds centered on wide and tall images. Reserves
  space for visible stars outside the subject on the Starry background.
- Clips SVG fragments to their own viewport so stripes cannot bleed into
  adjacent tiles. Reuses fixed-point gradient samples and frame crossings
  within a row and keeps caller-owned row padding intact.

The revised render contract is `hashavatar/render/v2-alpha5`. The catalog,
identity and pixel-format contracts have not changed. The same request can
produce new pixels and SVG. Rebuild previews and invalidate any old caches
that do not use the versioned asset keys.

## Assurance

- Adds paired CPU and SVG review sheets and independent tests for landmark
  alignment, palette variation, clipping, and small accessory visibility.
- Adds opt-in [catalog checks](../docs/CATALOG_CONTRACT.md#verification)
  for all 7,585,890 canonical explicit styles at minimum size, all 1,830,488
  ordered layer requests under each policy, and all 2,015 catalog combinations
  through the four enabled codecs. Separate fixtures exercise automatic
  replay and maximum dimensions.
- Adds exact WebP/PNG decode-to-canonical comparisons, bounded JPEG/GIF lossy
  evidence, writer-failure tests, key tests, scratch-reuse tests, and a bounded
  format/writer fuzz target.
- Adds codec-free/default/per-format/all-format dependency and build gates,
  MSRV checks, package inspection, a reproducible core archive, and stable
  formats/facade file-list evidence. Their registry archives remain deferred
  while prerelease dependencies are intentionally unpublished.

The alpha.5 visual baseline is accepted only after reviewing complete raster
and SVG contact sheets and testing the exact candidate in
`hashavatar-website`. Exact 1.3 pixels remain available from the `release/1.3`
branch; 2.0 preserves subject identity and visual intent, not the old floating-
point raster implementation.

Pentest the exact implementation-stop commit announced by the maintainer. The
permanent digest is added only after the external review passes.
