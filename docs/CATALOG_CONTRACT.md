# Catalog Contract

`CATALOG_CONTRACT_ID` is `hashavatar/catalog/v2-alpha4`.

Alpha.5 retains the Hashavatar 1.3 catalog of 31 families, 13 backgrounds, five
frame shapes, nine non-empty accessories, six palettes, and eight expressions.
It changes composition semantics by replacing the single optional accessory
with a bounded typed stack. No new family IDs were added.

## Stable Identifiers

`AvatarKind::catalog_id()`, `AvatarBackground::catalog_id()`,
`AvatarShape::catalog_id()`, and `AvatarAccessory::catalog_id()` preserve the
corresponding 1.x identifier order. Palettes and expressions retain their 1.x
order beginning at zero.
The complete ordered arrays are exposed as `ALL`. `from_byte` selects through
that order without hard-coded modulo counts.

The IDs identify semantic choices, not 1.x pixels. The canonical fixed-point
renderer therefore requires a new style-version and cache namespace. Alpha.5
corrected the prerelease port's palettes and recognizable family geometry after
its first comparison with the deployed 1.3 website; this intentionally changed
2.0 prerelease pixels without changing semantic IDs. The revised render
contract is `hashavatar/render/v2-alpha5`; it is separate from the catalog
contract and the identity namespace.

Existing IDs must never be reordered or reused. Adding a future entry appends
an ID under a new catalog contract and requires mapping, aggregate-KAT,
migration, and release-note updates.

## Capabilities

Every family supports every background, frame, and palette. The immutable
`AVATAR_FAMILY_CAPABILITIES` manifest states whether a family has face anchors
and therefore supports currently admitted accessory slots and expressions.

Object and symbol families without face anchors are paws, planet, rocket,
mushroom, cactus, cupcake, pizza, icecream, diamond, coffee-cup, and shield.
Callers must not infer capabilities from enum names or duplicate this list.

## Derivation

Explicit styles are strict. `AvatarStyle::automatic` derives palette,
expression, and two accessory requests from separate existing labeled samples,
then uses the frozen fallback policy in `LAYERED_STYLE_CONTRACT.md`. Family
geometry and color samples remain separately scoped by family label.

## Verification

The normal suite prepares every valid layer set at maximum dimensions with
a path-clipped frame and a command-heavy background. It also checks eye and
mouth placement, accessory visibility, palette variation, centering, and
ordered per-family fingerprints. The [artwork freeze](STABILITY.md#artwork-freeze)
uses the outputs at `46be99e` as its reference.

The routine fingerprint covers 2,015 automatic requests at 89 x 73 (all
family/background/frame combinations) and 160 four-accessory requests at
81 x 127 (every face and expression). The extended fingerprint covers every
explicit style below. Each SHA-512 entry in `tests/catalog_matrix/*.sha512`
is for one family, in catalog iteration order. Each request contributes
the raw RGBA8 bytes, SVG document, and, for routine automatic cases, an SVG
fragment. Each byte string is prefixed with its length as a little-endian
`u64`. The two suites use separate fingerprints. Neither hashes asset keys
as a substitute for rendering.

The longer tests are opt-in:

```bash
cargo test --release --test catalog_matrix -- --ignored --nocapture
cargo test --release -p hashavatar-formats --all-features --test formats -- --ignored
```

- Each of the 20 faces admits 132 unordered compatible stacks including the
  empty stack. Seven expressions allow all 132; `Cool` permits 48. That is
  972 expression/stack pairs per face. The 11 objects each allow one pair:
  the default expression and no accessories.
- The 19,451 pairs across the catalog, six palettes, 13 backgrounds, and five
  frames give **7,585,890** explicit styles. For one fixture at 64 x 64 the
  test executes RGBA8 and parses SVG for each. It checks for duplicate layer
  pixels and asset keys within each family/palette/background/frame group.
- There are 7,381 ordered stacks of length zero through four, including
  duplicates. Across 31 families and eight expressions, **1,830,488**
  requests exercise both strict errors and deterministic fallback.
- Separate fixtures test frame clipping, disconnected accessories, replaying
  automatically selected styles, and padded surfaces at the dimension limits.
  The format matrix encodes and decodes each of the 2,015 family/background/
  frame combinations through all four codecs using automatic layers.

These are finite catalog checks, not exhaustive tests of all possible
identities, seeds, or dimensions. Compare the raster and SVG sheets with
the 1.3 reference during visual review. Checksums detect subsequent drift,
not whether a face or expression is recognizable.
