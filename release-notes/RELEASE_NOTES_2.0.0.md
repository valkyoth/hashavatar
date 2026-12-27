# Hashavatar 2.0.0

Hashavatar now prepares one validated scene from an identifier and a style.
Inspect the resolved layers and resource budget once, then render RGBA pixels,
write SVG or encode an image without rehashing the identifier. The same
geometry drives all three paths.

**Upgrading from 1.x:** the catalog keeps its identifiers, but pixels, SVG
and cache keys change. Use a new cache namespace and keep existing assets
available during rollout. Start with the [migration guide](../docs/MIGRATION_2.0.md)
and [working examples](../README.md#quick-start).

## Packages and compatibility

All six crates share version `2.0.0`, Rust 2024 edition and a minimum Rust
version of **1.90.0**. Development and release builds use Rust 1.101.0.
The workspace uses Cargo resolver 3. Most applications need only
`hashavatar = "2.0.0"`.

| Crate | Use it for |
| --- | --- |
| [hashavatar](../README.md) | Prepared requests, RGBA, SVG and lossless WebP by default |
| [hashavatar-core](../crates/hashavatar-core/README.md) | Portable `no_std` rendering, with `alloc` enabled by default |
| [hashavatar-formats](../crates/hashavatar-formats/README.md) | Feature-selected codecs, writer APIs, metadata and encoded keys |
| [hashavatar-heapless](../crates/hashavatar-heapless/README.md) | All 31 families in caller storage without a global allocator |
| [hashavatar-schema](../crates/hashavatar-schema/README.md) | Versioned rendering requests, optional Serde and JSON Schema |
| [hashavatar-gpu](../crates/hashavatar-gpu/README.md) | Portable device planning and opt-in native Metal or Vulkan rendering |

The facade without default features drops codecs, not allocation. Use
`hashavatar-heapless` for allocator-free builds and check Cargo feature
unification. The previous renderer remains on `release/1.3` for maintenance.

## Requests, identity and keys

- Replace free-function rendering with `AvatarRequest::new(...)` or
  `AvatarRequest::builder(identity)` and call `prepare()`. A
  `PreparedAvatar` owns the validated scene. Public outputs no longer expose
  image-library types. Use `AvatarError` for core failures and `FormatError`
  for encoding. The original borrowed `CatRequest`, `CatTraitVector`,
  `PreparedCat` and transitional `CatError` alias remain available.
- `AvatarIdentity` streams length-prefixed tenant, style version and identifier
  components into domain-separated SHA-512. It retains no raw input and
  redacts debug output. Separate family and trait labels replace mutable
  RNG state and selectable identity hash algorithms.
- Pin tenant and style version explicitly. For sensitive low-entropy IDs,
  supply a keyed pseudonym. Neither a public avatar nor its key is a secret.
- `IdentityCacheKey` identifies the derived identity. `AvatarAssetKey` binds
  the render request. `CatalogVersion` and `RenderContractId` distinguish
  catalog and artwork changes. `PixelDigest` hashes dimensions and visible
  rows under a versioned pixel contract, skipping padding and avoiding a
  second image-sized allocation.
- `SemanticEncodedAssetKey` binds the asset and encoder settings. Use
  `BuildEncodedAssetKey` with a new `EncoderBuildId` when provider versions,
  targets or build settings change. Hash the bytes themselves for content
  addressing. See [derivation contracts](../docs/DIGEST_AND_DERIVATION_CONTRACT.md).

## Catalog and artwork

The [catalog](../docs/CATALOG_CONTRACT.md) retains 31 families and the
existing identifier order. Each family supports all 13 backgrounds, five
frames and six palettes. Use `AVATAR_FAMILY_CAPABILITIES` to distinguish the
20 families with face anchors from the 11 without them.

| Option | Choices |
| --- | --- |
| Background | Themed, white, black, dark, light, transparent, polka-dot, striped, checkerboard, grid, sunrise, ocean, starry |
| Frame | Square, circle, squircle, hexagon, octagon |
| Palette | Default, neon mint, pastel pink, crimson, gold, deep sea blue |
| Expression | Default, happy, grumpy, surprised, sleepy, winking, cool, crying |
| Accessory | Glasses, hat, headphones, crown, bowtie, eyepatch, scarf, halo, horns |

`AccessoryStack` accepts up to four items. Typed slots, exclusions and
canonical drawing order make layout independent of insertion order.
Explicit styles reject unsupported layers, duplicate slots and collisions.
`AvatarStyle::automatic` derives choices independently and uses a frozen
fallback order. `ResolvedStyle` and `LayoutReport` show accepted, adjusted,
substituted and rejected choices. See [layer rules](../docs/LAYERED_STYLE_CONTRACT.md).

All 31 subjects were reworked after website comparisons. Family-specific
geometry, three-tone defaults and lighter themed gradients replace the
initial generic designs. Named palettes retain identity variation even on
transparent backgrounds. Subjects and layers share a centered square based
on the shorter side. Circular backgrounds stay centered on wide and tall
images, and stars remain visible around the subject.

Facial expressions replace the relevant eyes or mouth instead of drawing
duplicates. Eyepatches leave one eye visible, winks follow that eye, and
neckwear sits below the mouth. The visual pass restored the fox's split
smile and the wizard's visible mouth, clarified grumpy and surprised
expressions, and corrected clipped details and four-accessory path budgets.
The [artwork freeze](../docs/STABILITY.md#artwork-freeze) is based on
`46be99e`. Regenerate previews made with earlier artwork.

## Rendering and storage

- Private checked Q16.16 geometry replaces floating-point rendering. Scenes
  support rectangles, ellipses, lines, paths, even-odd and nonzero fills,
  fixed-step quadratic and cubic curves, clips, opacity groups, linear
  gradients and integer source-over composition. Rasterization reuses
  gradient samples and frame crossings within a row.
- `SceneReport` and `ResourceBudget` expose command, path, stack, RGBA and
  work estimates. Validation charges active clip work for every enclosed
  command. A 2048 × 2048 image needs 16 MiB for RGBA alone.
- `render_rgba()` returns tightly packed, straight-alpha RGBA8.
  `render_into()` validates a padded `RgbaSurfaceMut`, clears prior visible
  pixels for transparent output and preserves padding and trailing bytes.
  `ReusableRgbaBuffer` wipes old storage before replacement. If reservation
  fails, existing pixels survive. Allow space for both allocations during growth.
- SVG supports documents, fragments, caller-selected ID prefixes, escaped
  accessibility text and streaming writers. Fragments clip to their own
  viewport. Exact fixed-point decimals preserve shared geometry. Owned
  output is limited to 64 KiB and compacted before return.
- For [caller-owned storage](../docs/HEAPLESS_CONTRACT.md), use `Workspace`
  for the complete catalog, `Storage<C, P>` for fixed budgets or `prepare_in`
  with initialized slices. `storage_requirements()` counts commands, paths and
  tightly packed pixels; it does not validate the final scene. Insufficient
  storage leaves pixel output untouched. Account separately for the stack
  and output. Caller-provided slots and pixels are not wiped by the library.

## Encoding

WebP is the only default codec. Enable individual features or `all-formats`
for all five. Exhaustive matches must handle every `AvatarOutputFormat`
variant, even when disabled. Disabled formats fail before rendering or writing.

| Feature | Settings | Transparency |
| --- | --- | --- |
| `webp` | Lossless VP8L | Full |
| `png` | Best compression, adaptive filter | Full |
| `jpeg` | Quality 92, composited over white | None |
| `gif` | Single frame, speed 1 palette quantization | Binary |
| `avif` | Lossless AV1 GBR8, fast preset, one thread | Full |

The first four formats use image 0.25.10. AVIF uses Heifer 1.10.0.
`encode` returns owned bytes. `encode_to_writer` and
`encode_to_writer_with_scratch` support streaming destinations. Metadata
includes media type, extension, encoded length, transparency support,
provider, resource information and keys.

Owned outputs no longer retain oversized staging allocations. Successful
append-only encoding wipes the written prefix without touching unused pages.
Failed encodes and discarded codec buffers retain full cleanup. Invalid
writer counts return errors. A panicking writer is not called again during
cleanup. After a partial write, retry with a fresh destination.

Check `FormatResourceBudget::for_avatar` before dispatch. Include conversion
scratch, compaction, codec memory and concurrent work. AVIF buffers the
entire file before writing; a disconnect cannot cancel compression.
See [format contracts](../docs/FORMAT_CONTRACT.md) and
[AVIF measurements](../docs/AVIF_ADMISSION.md).

## Request documents and GPU rendering

`hashavatar-schema` provides a typed V1 document with no default features
(`no_std + alloc`). It carries catalog, renderer, namespace, dimensions, seed,
style and resolution policy. `AvatarStyle::is_automatic()` preserves selection
mode. Enable `serde` for JSON or `json-schema` for a standalone schema snapshot.
Pass original bytes to `from_json` for the 12 KiB bound and duplicate-key
checks. Serialization includes identity and namespace text. Authorize tenant
choices in the application and call `prepare()` to validate layer compatibility.
See the [V1 contract](../docs/SCHEMA_CONTRACT.md),
[example request](../crates/hashavatar-schema/schema/example-v1.json) and
[service example](../crates/hashavatar-schema/examples/service.rs).

The GPU planner requires no allocator, graphics dependency or adapter.
Core's optional `backend-v1` exposes borrowed validated operations, not
scene construction. Enable `metal` on macOS or `vulkan` on Linux and Windows
for native execution. Both require 64-bit shader integers. Choose the
adapter, logical buffer budget, timeout and fallback policy explicitly.
Software adapters require permission. Reuse one queue and pipeline serially.

Missing, lost and unsupported devices are distinct outcomes. Failures
return no partial pixels and never start CPU work implicitly. A timeout does
not cancel submitted work. Keep GPU results in a separate cache; only CPU
pixels define canonical digests. See the [GPU contract](../docs/GPU_CONTRACT.md)
and [rendering example](../crates/hashavatar-gpu/examples/render.rs).

## Verification and release controls

The implementation began with a single themed Cat, a 16-command scene
and an 8 KiB SVG bound. Those were prototype limits. The renderer grew to
support the full catalog, followed by composable layers, prepared requests,
encoding, caller storage, request documents and GPU execution. Early GPU
work covered planning only; the initial provider trial did not pass the
dependency policy. The final provider and its exceptions are documented
in the GPU contract. Development checkpoints were source-only, not separate
crates.io releases.

- The current scene supports 64 commands and eight paths. Flat scene
  validation checks coordinates, paint, clip stacks and path bounds.
  The original Cat slice covered the themed background, ears, head,
  muzzle, eyes and nose before extending the compiler to every family.
- The catalog suite pins per-family RGBA and SVG fingerprints for 2,175
  routine requests and 7,585,890 explicit styles at minimum size. It also
  checks 1,830,488 ordered layer requests under both policies, automatic
  replay, maximum dimensions, padding, clipping and layout. Raster and SVG
  review sheets use fixed output paths.
- The five-codec matrix covers 10,075 round trips across 2,015 catalog
  combinations. WebP, PNG and AVIF recover canonical RGBA exactly in this
  corpus; JPEG and GIF have explicit lossy bounds.
- GPU comparisons cover 25,537 renders per adapter, including layered styles,
  nonaligned rows and boundary sizes. Radeon RX 9070 XT and llvmpipe matched
  CPU output at `33fa176`. Apple M2 Pro matched at `ef49092`.
- Stable local checks covered 116 extended tests, 89 feature profiles,
  six API snapshots, 11 bounded Kani proofs, parser-backed SVG, writer
  failures, no-allocation tests and cross-target fingerprints. All 76
  website tests passed against packaged dependencies. The release gate
  produced reproducible archives and SPDX and CycloneDX inventories.
- Bounded Kani coverage grew from five arithmetic and admission checks to
  seven renderer checks, then added catalog selection, accessory capacity
  and two caller-storage proofs. Cortex-M and Wasm link probes check the
  allocator-free profile. The schema suite covers all four feature profiles,
  invalid documents, round trips, schema alignment and rendering parity.
- First-party Rust forbids unsafe code. Checks enforce the production panic
  policy, 500-line source limit, source and license rules, feature isolation,
  locked advisories and compilation of bounded fuzz harnesses. The release
  script uses a repository-owned plan, checks tag and registry ownership,
  and verifies checksums in dependency order. The facade excludes repository
  administration, drafts, fuzz inputs, review records and generated files.

See [verification scope](../docs/VERIFICATION.md),
[security controls](../docs/SECURITY_CONTROLS.md) and the
[consolidated review record](../security/pentest/v2.0.0.md).
