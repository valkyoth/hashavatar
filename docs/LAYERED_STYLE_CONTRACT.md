# Layered Style Contract

Alpha.4 introduced bounded, deterministic visual composition to the canonical scene.
No layered operation bypasses scene validation or has a separate raster/SVG
implementation.

## Requested Style

`AvatarStyle::new` creates a strict explicit style with the default palette,
default expression, and an empty accessory stack. The alpha.5 artwork changes
pixels even for layer-free styles; see [migration guidance](MIGRATION_2.0.md).

`AccessoryStack` stores at most four accessories without allocation. Exceeding
`MAX_ACCESSORY_LAYERS` returns `AvatarError::AccessoryCapacity` without partial
growth. Accessories have frozen identifiers and typed slots:

| Slot | Admitted built-ins |
| --- | --- |
| Aura | halo |
| Headwear | hat, crown, horns |
| Earwear | headphones |
| Facewear | eyepatch |
| Eyewear | glasses |
| Neckwear | bowtie, scarf |

Back, handheld, and foreground slots are reserved semantic identifiers. They
do not claim admitted built-in accessories in alpha.5.

## Resolution

Explicit styles use `StyleResolutionPolicy::Strict` by default. A family
without face anchors rejects non-default expressions and accessories. Two
accessories in one slot are rejected, as are simultaneous facewear and
eyewear. `Cool` is an eyewear-like expression and conflicts with either of
those slots. All failures are typed and occur before scene execution.

`AutomaticFallback` first canonicalizes requests by slot and accessory ID.
It then uses the frozen `AvatarAccessory::ALL` order to replace a conflicting
layer with the first supported unoccupied non-colliding slot. If no candidate
exists, the request is explicitly reported as rejected. Unsupported
expressions become `Default`; a conflicting `Cool` expression becomes `Happy`.

Halo plus headwear and headwear plus earwear are both admitted with fixed
vertical adjustments. Family-specific corrections are integer basis-point
transforms. Resolution never depends on caller insertion order, hash-map order,
floating point, platform state, or mutable RNG state.

`AvatarStyle::automatic` derives two accessory requests, one expression, and
one palette from independent labeled trait samples, then applies the same
fallback policy.

## Reports And Ordering

`PreparedAvatar::resolved_style()` returns the exact effective palette,
integer color roles, expression, and accessories consumed by compilation.
`layout_report()` returns family anchors plus every accessory and expression
decision as accepted, adjusted, substituted, or rejected.

Accepted layers are sorted by `(z-band, slot ID, accessory ID)`. Halo and horns
use the behind-subject band, expressions use the expression band, and other
accessories use the foreground band. Reordering equivalent input stacks cannot
change the resolved style, report, scene, raster pixels, or SVG.

All family landmarks are in basis points of a centered square with side
`min(width, height)`. The subject, eyes, mouth, headwear, earwear, and
neckwear share this transform. For example, on a 200 x 100 canvas an eye at
`(3800, 5000)` maps to `(88, 50)`. A circular frame and its background
also use that square. Other frames and backgrounds span the canvas.

The expression layer draws the eyes once. An eyepatch replaces the viewer's
left eye and a wink moves to the uncovered eye. `Cool` supplies shades and
keeps the native mouth. Other non-default expressions replace the native
mouth as well as adjusting the eyes or brows where appropriate. Headwear
can replace a built-in hat, crest, or horns. These artwork details are not
additional requested accessories.

The default palette selects among three family-specific tones for the
primary or secondary color, such as a coat or frosting. Each palette
varies its primary, secondary, and accent colors within
bounded ranges using the corresponding identity samples. The same palette
name is not a promise of identical RGB values across identities.

## Capabilities

`AvatarKind::capabilities()` is authoritative. Face-capable families admit all
currently populated accessory slots and expressions. Object/symbol families
without face anchors admit palettes, backgrounds, and frames but reject manual
face layers. Automatic attempts are reported rather than silently skipped.

## Assurance

See the [catalog matrix](CATALOG_CONTRACT.md#verification) for the automated
checks. Run `cargo run --example layer_raster_sheet` to generate paired
PPM/SVG sheets in `target/visual-review/`. The `stacks` sheet includes a
four-accessory combination for each expression on every face. Fuzzing
compares forward and reverse stack resolution, and Kani proves fail-closed
fixed-capacity admission.
