# Failure Contract

Public request, namespace, dimensions, scene structure, SVG options, surface
stride, buffer length, and request/surface dimension equality are validated
before rendering begins. These failures do not modify caller output.

Style preparation returns typed errors for accessory-stack capacity,
unsupported family layers, duplicate accessory slots, exclusion collisions,
unsupported expressions, and expression/face-layer collisions. These failures
occur before canonical scene execution. `AutomaticFallback` converts only the
documented compatibility cases into immutable report decisions; allocation,
numeric, surface, scene, and writer errors are never converted into fallback.

Disabled format selection fails with `FormatDisabled` before rendering or
writer modification when its feature is absent. Canonical render/allocation
failure also occurs before codec output. Once an encoder writes, a writer or
codec error may leave an arbitrary partial image prefix; retry with a fresh
destination. `encode_to_writer_with_scratch` may leave caller-owned RGBA
scratch containing complete or partially modified public pixels. If a writer
panics, the panic propagates; the counting adapter will not re-enter that writer
from codec cleanup during unwinding. This cannot recover an abort. Codec-owned
temporary state is outside Hashavatar's cleanup control.

[Caller storage](HEAPLESS_CONTRACT.md) failures never change output
pixels. Scene slots can be partially populated on failure; only successful
preparation yields an executable borrow. `StoredAvatar::write_svg` follows
the same streaming contract as owned preparation.

GPU requirements propagate core errors, never a partial command stream or
fallback. Device negotiation returns a typed `GpuError` unless the caller
explicitly selects `Fallback::AllowCpu`, which retains the error in
`Decision::UseCpu`. Neither result submits work or modifies output.

The optional [native GPU renderer](GPU_CONTRACT.md#native-execution) returns
setup, scene and packing errors directly. Negotiation and execution errors
can instead produce `Outcome::UseCpu(reason)` under explicit fallback.
Neither failure path exposes pixels. Zero timeout skips dispatch; a failure
during execution retires the device for this renderer. Reopen before retry.
A timeout bounds the completion wait, not native driver lifetime.

AVIF encoder rejection returns `FormatError::Avif` before the first write.
Writer failure returns `FormatError::Write`; a zero-length write before
completion or an impossible count greater than the supplied length fails
without publishing success metadata. An error cannot cancel compression.

`AvatarRequestDocumentV1::from_json` returns `JsonError::TooLarge`
before parsing oversized bytes and `JsonError::InvalidDocument` for rejected
JSON or fields. Serialization failure returns `JsonError::Serialization`.
Successful decoding does not resolve layers; `prepare()` returns the same
typed compatibility errors as a direct request. See the [V1 contract](SCHEMA_CONTRACT.md).

Once canonical raster execution begins, a later arithmetic or internal scene
error may leave visible bytes partially modified. Row padding is never part of
the renderer's write range. Retry with a fresh or intentionally reset surface.
The owned-image path discards its private allocation on failure.

`PreparedAvatar::write_svg` and the specialized `PreparedCat::write_svg`
validate scene and options before the first write. A
destination `fmt::Write` failure returns `AvatarError::SvgWrite` and may leave an
arbitrary valid prefix in the destination. Retry with a fresh destination.
Owned SVG output is capped at 64 KiB. It uses fallible reservation for
the staging buffer and for compacting the result to the document length.
During compaction both allocations coexist. Reservation failure returns
`AvatarError::Allocation`. Owned image encoding similarly returns
`FormatError::Allocation` if it cannot compact an oversized output buffer.

The crate promises deterministic typed errors for admitted checks, not strong
exception safety after execution starts. A global allocator may abort rather
than report allocation failure depending on application configuration.
