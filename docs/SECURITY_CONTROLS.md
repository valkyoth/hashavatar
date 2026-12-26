# Security Controls

Hashavatar turns bounded identity bytes into public visual artifacts. Its main
security concerns are panic avoidance, resource exhaustion, deterministic
output, namespace separation, safe SVG, sensitive temporary lifetime, and
supply-chain scope.

## Enforced Controls

- `hashavatar-core`, `hashavatar-heapless`, `hashavatar-schema`,
  the GPU planner and the facade support `no_std`. The formats crate and
  optional native GPU runtime need `std`. All workspace libraries forbid
  first-party `unsafe`.
- Public dimensions are validated as `64..=2048` before preparation.
- Identity input is capped at 1024 bytes; tenant and style-version components
  are capped at 128 bytes each.
- Identity components are length-prefixed and SHA-512 domain separated.
- Trait samples use separate domain-separated labels, so adding a trait cannot
  shift mutable RNG state or correlate fields by consuming adjacent bytes.
- The core request does not retain raw identity or namespace input.
- The optional [V1 document](SCHEMA_CONTRACT.md) retains text in bounded,
  drop-cleared secret strings until conversion or drop. Debug is redacted;
  serialization deliberately exports the text. `from_json` enforces 12 KiB
  before parsing and rejects duplicate, unknown and missing fields.
- Identity and trait components stream directly into SHA-512; derived digest
  ownership uses `sanitization::Secret`. Allocating builds use
  `sanitization-crypto-interop`; allocator-free builds use the same `sha2`
  with its upstream cleanup feature enabled directly.
- [Caller storage](HEAPLESS_CONTRACT.md) has no allocation fallback. Slots,
  scratch, output and external writers are caller-owned, not wiped.
- Geometry uses checked signed Q16.16 values. No floating point is used.
- The canonical scene is private and capped at 64 commands, eight paths, 48
  lowered points per path, and eight levels each of clip and opacity stacks.
  Validation rejects malformed commands, stack imbalance, invalid paint or
  geometry, degenerate shapes, bad path references, and arithmetic failure.
- All executors require validated scenes. A stored raster scene is validated
  at preparation and remains exclusively borrowed through execution.
- Raster allocation, stride, and visible-row lengths use checked arithmetic;
  owned allocations use fallible reservation.
- Pixel writes use checked offsets and bounds-checked slices.
- Raster loop bounds are clipped to validated output dimensions.
- `SceneReport` exposes exact RGBA bytes and conservative pixel-test work,
  including every active clip predicate for each enclosed command's candidate
  pixels.
- Accessory requests are fixed-capacity, canonicalized without allocation, and
  resolved before scene compilation. Strict incompatibilities fail with typed
  errors; automatic substitutions and rejections are immutable report data.
- Family anchors, palette roles, transforms, collision rules, and fallback
  order are integer-only and independent of insertion or hash-map order.
- `AvatarIdentity` retains only a guarded domain-separated digest, redacts
  `Debug`, and is consumed by transactional preparation.
- Identity, canonical asset, semantic encoded, and build-bound encoded keys use
  independent length-prefixed SHA-512 domains. They are public correlatable
  cache identifiers, not authentication secrets.
- Reusable RGBA storage is wiped before replacement and on drop. Growth
  reserves a separate allocation first, so a failed reservation preserves
  the old pixels. Budget both allocations during growth. Failed or replaced
  encoding buffers and JPEG conversion scratch are sanitized. Successful
  output belongs to the caller.
- [GPU preflight](GPU_CONTRACT.md) is read-only and runs no device code.
  Application-supplied device limits and capability claims are not trusted
  execution tokens. A fallback decision never bypasses CPU admission.
  Logical buffers exclude host copies, driver overhead and concurrent work.
- The [native GPU renderer](GPU_CONTRACT.md#native-execution) checks granted
  limits and uses a fixed shader and private queue. Only complete mapped
  rows are returned. Execution failures retire the renderer. A timeout does
  not cancel submitted work. Trust the native loader, layers and driver;
  third-party unsafe code and device memory are outside our cleanup controls.
- Codec features and dependencies are isolated in `hashavatar-formats`.
  Disabled formats fail before rendering/writing; codec scratch remains
  application-budgeted and codec-owned buffers cannot be sanitized here.
  [AVIF](AVIF_ADMISSION.md) is single-threaded per call, not cancellable
  during compression, and buffers the complete file even for writer output.
  Limit concurrent jobs before rendering. The 16 MiB RGBA cap does not
  bound the encoder, encoded file, or process RSS.
- Pixel fingerprints stream visible rows through fixed-size, clear-on-drop
  SHA-512 state without allocating another image-sized buffer.
- Caller surfaces are prevalidated and preserve all row-padding bytes.
- Source-over compositing, opacity, gradients, paths, and curve lowering are
  integer-only and covered by explicit contracts.
- SVG caller prefixes are restricted to a safe ASCII identifier grammar.
  Accessibility strings are XML escaped before entering markup.
- Owned SVG writes are capped at a 64 KiB pre-reserved document bound; writer
  failures return a typed error with documented partial-prefix behavior.
- SVG is tested with an XML parser across the complete catalog, including
  non-square clip-path semantics.
- Production code is checked for panic-like sites; debug and release pixel
  fingerprints must match.
- Rust source files are capped at 500 lines to keep review boundaries small.

## Application Responsibilities

Limit source bytes before buffering and parse original JSON, not an
intermediate map. Generic Serde, third-party diagnostics, parser scratch
and serialized output are outside the adapter's input-limit and cleanup
guarantees. Authorize tenant choices independently of document validation.

A valid 2048 by 2048 raster returns 16 MiB. Hashavatar bounds one request but
cannot control process-wide concurrency. Servers must use a semaphore or an
equivalent admission controller, set request and rate limits, and account for
`ResourceBudget`, `FormatResourceBudget`, returned bytes, codec-owned memory,
and application/network overhead.

SHA-512 is deterministic hashing, not password hashing. A visible avatar can
support offline dictionary testing of low-entropy identifiers. Applications
that treat identifiers as sensitive should first derive a keyed,
domain-separated pseudonym with a separately managed secret and pass only that
pseudonym to Hashavatar. Hashavatar does not own application key storage or
rotation policy.

Returned `CanonicalRgbaImage`, SVG, and encoded bytes are caller-owned public
artifacts. The crate does not wipe them. Callers with an unusual requirement to
remove rendered output from memory must use a reviewed caller-side cleanup
container after use.

## Accepted Limitations

- Input length is not hidden; hashing time can depend on component lengths. Callers needing
  length hiding must normalize or pad input before the crate boundary.
- Rendering time varies with admitted geometry and dimensions. Identity and
  namespace values must not be treated as timing-protected secrets.
- Secret cleanup is best effort under Rust drop semantics. It cannot guarantee
  removal from registers, compiler spills, allocator metadata, swap, crash
  dumps, hibernation, or hardware state, and it does not run after process
  abort.
- Digest output is copied between dependency and secret-container boundaries.
  Those unavoidable by-value copies are not a claim of perfect physical
  erasure.
- Allocation failure is returned where fallible Rust allocation APIs permit.
  A global allocator may still abort the process under its configured policy.

Do not report an accepted limitation as a vulnerability unless code contradicts
this document, a cleanup API fails its stated contract, or a new concrete
exploit path exists.

## Assurance

The gate includes strict Clippy, debug/release KATs, parser-backed SVG tests,
MSRV checks, cross-target core compilation, per-format feature isolation,
codec round trips, fuzz-harness compilation, eleven bounded Kani proofs, RustSec,
cargo-deny, package inspection, unsafe/panic policy checks, and reproducible
archive comparisons for every crate. Independent pentest
digests are retained under
[`security/pentest`](../security/pentest/README.md).

These controls improve assurance but are not a claim of formal verification,
constant-time rendering, or fitness for a specific regulatory classification.
