# GPU backend contract

The [hashavatar-gpu](../crates/hashavatar-gpu/README.md) crate depends
on core with defaults off and `backend-v1` enabled. Its default planner
is allocation-free and never loads a driver. Alpha.10 adds native execution
only through the companion's `metal` feature on macOS or `vulkan` on Linux
and Windows. Both can be enabled in a portable application. No
facade or codec feature selects it. Only CPU pixels are canonical.

## Read-only V1

Only a successfully prepared `PreparedAvatar` can lend a
`backend::v1::Scene` through `backend_scene_v1()`. The view carries the
validated report and dimensions. `commands()` yields semantic operations
in painter's order, starting with the canvas fill. Propagate both iteration
and item errors; never submit a prefix. A path exposes its own ordered
vertices, closure and winding rule, not arena indices. A path can occur
more than once. Callers cannot turn individual command values into an
executable scene. There is no deserializer or mutable scene handle.

Coordinates, radii and stroke widths are signed Q16.16 pixel units, with
positive X right and positive Y down. Rectangles use left, top, right,
bottom. Colors are straight-alpha sRGB RGBA8. Linear gradients clamp at
their endpoints. Clips intersect, opacity multiplies, and the two stacks
are independent. CPU rendering remains authoritative for sampling, integer
rounding, compositing and `PixelDigest`. The protocol is a view of public
artwork, not a way to retrieve identity bytes or a canonical serialization.

V1 fixes these semantics and its exhaustive command, clip, paint and rule
variants. New incompatible operations require a new version, not a silent
reinterpretation of V1. Private storage, fixed-point types and Rust memory
layouts are not an ABI. Planning metadata is not an asset key. Never reuse
a CPU digest as a claim about a different backend's output.

## Negotiation

1. Call `Requirements::for_avatar` to inspect the prepared avatar. It walks
   the actual commands and propagates core errors before fallback is considered.
2. Select the backend, adapter, device and compute queue in the application.
   Supply `DeviceStatus` for that pair. For an available pair, report the
   device's **granted** limits and the translator's V1 features and stack
   capacities. Do not copy adapter maxima or infer drawing support from an
   API name. The only output is straight-alpha sRGB RGBA8 with readback.
3. Call `negotiate` with an explicit logical buffer budget, software adapter
   permission and fallback policy. Unknown adapters are rejected even when
   software is allowed. A lost or unavailable device or missing adapter
   produces a distinct error. Protocol mismatch, unsupported output, missing
   drawing semantics, depth, compute, dispatch and memory limits fail closed.
4. `Fallback::Deny` returns the typed failure. `Fallback::AllowCpu` returns
   `Decision::UseCpu(reason)`. The caller must still admit CPU resources
   and choose whether to render. Neither outcome executes a fallback.

`Decision::Compatible` applies only to the supplied snapshot. It is not a
validated device handle or submission token. Recompute for each scene and
recheck device state and ownership before future execution. The planner
does not authenticate capability claims. Use application configuration,
not an untrusted request, to supply device and budget information.

## Logical resource model

| Resource | Checked V1 planning rule |
| --- | --- |
| Scene storage | 64-byte header + 128 bytes per command + 8 bytes per referenced vertex, counting repeated references |
| Output | Width times four rounded up to 256 bytes per row, multiplied by height |
| Readback | Separate buffer of the same padded size |
| Total | Scene + output + readback; each allocation must also fit the device's maximum buffer size |
| Bindings | Two compute storage bindings; both scene and output must fit the binding limit |
| Dispatch | 8 by 8 threads, at least 64 invocations, ceiling division per axis, one Z layer |

These are reservations, not a binary layout or an upper bound on process
memory. At 2048 square, output and readback alone consume 32 MiB. Account
separately for simultaneous requests, staging, host copies, driver resources,
alignment between allocations, pipelines, and synchronization. Zero or
insufficient effective limits cannot authorize work.

## Native execution

Import `hashavatar_gpu::native` on supported targets. The macOS build uses
Metal directly, not a Vulkan translation layer. Linux and Windows use Vulkan.
Both compile the same WGSL kernel and use the same scene packing and readback
code. There is no runtime switch between backends. `Image::backend()` reports
`Backend::Metal` or `Backend::Vulkan`.

Use a dedicated blocking worker. Select an `Adapter` from `Adapter::enumerate()`
and call `open()` once. Require hardware unless software is a deliberate
choice; virtual and unidentified devices are rejected. Opening checks
64-bit shader integer support and requests a private device and queue.
The renderer caches the pipeline and layout, not user buffers. Device
selection, concurrency, admission, recovery and scheduling belong to the
application. Do not select drivers or devices from request fields.

`Renderer::render` rechecks the prepared scene and the granted limits on
every call. It does not accept a preflight decision, raw shader, command
bytes or caller-supplied device profile. Checked little-endian packing
writes the complete V1 stream. A fixed WGSL kernel runs one invocation
per visible pixel, applies clips and opacity in order and composites using
integer arithmetic. Wide product comparisons avoid floating-point rounding
on ellipse and stroke boundaries. The host clears all output bytes, including
padding, before dispatch. It waits for the submitted work and successful
mapping, verifies length and zero padding, then returns only tight rows.

- `Outcome::Rendered` owns public straight-alpha RGBA8. Its contract ID is
  `hashavatar/gpu/metal-wgsl-rgba8/v1` or `hashavatar/gpu/vulkan-wgsl-rgba8/v1`.
  Never use a CPU pixel digest to
  describe GPU bytes. Separate caches by backend, device/driver and build
  or hash the actual output for exact byte identity.
- Opening, scene and packing errors return directly. For negotiation or
  execution failures, `Fallback::AllowCpu` gives `Outcome::UseCpu(reason)`;
  `Deny` gives an error. Neither exposes partial data or starts CPU work.
- Zero wait skips submission. A nonzero timeout applies to the completion
  wait only. A timeout does not cancel work or bound driver calls, queue
  submission, initialization or destruction. After an execution failure,
  discard the retired renderer. Do not retry in an unbounded loop.
- Fresh buffers prevent application-level reuse before completion. The
  provider manages outstanding references and actual destruction. Host
  upload and failed unpacking scratch are sanitized on drop. Returned
  pixels, mapped memory, staging, driver caches and device memory have no
  erasure guarantee. At maximum size allow another 16 MiB for tight host
  pixels beyond the logical budget, plus staging and driver overhead.

## Provider boundary

The native path uses wgpu 31.0.1 with defaults off, `std`, `wgsl` and the
selected backend, pollster 1.0.3 to wait for setup, and sanitization with
`alloc`. wgpu validates WGSL through Naga and manages native resources
through its core/HAL. Metal calls through objc2-metal and Apple's native
frameworks, Vulkan calls through ash, dynamic loading and driver memory
management involve third-party unsafe Rust and native code. Trust the OS
loader, installed drivers, layers and process environment; isolate workers
where needed. First-party Rust forbids unsafe code. This is not a guarantee
against upstream panics, process failure, hardware faults or driver hangs.

The pinned provider adds three version-specific exceptions in `deny.toml`:

- `libloading 0.8.9` (via wgpu-hal and, for Vulkan, ash) uses ISC. Include the packaged
  [upstream notice](../crates/hashavatar-gpu/THIRD_PARTY_NOTICES.md).
- `gpu-allocator` needs `hashbrown 0.16.1` alongside the provider's 0.17.
- Derive and Windows dependencies need `syn 2.0.119` alongside syn 3.

No global license or duplicate allowance changes. Revisit these exceptions
on updates. The alpha.10 GPU archive is about 32 KiB compressed, versus
13.4 KiB for the alpha.9 planner. The planner still has no native dependency.
Review the resolved target graph, SBOM, notices and native environment for
each deployment. Independent provider review remains a stable-release gate.

## Verification

Run `scripts/check_gpu.sh` for feature isolation, preflight and native smoke
tests. The following test requires at least one usable adapter and checks
every supported adapter it finds. CI installs Mesa for Vulkan and cross-checks
Metal compilation. Run the Metal corpus on physical Mac hardware.

```sh
# macOS
cargo test --locked -p hashavatar-gpu --features metal --release --test native -- --ignored --nocapture
# Linux or Windows
cargo test --locked -p hashavatar-gpu --features vulkan --release --test native -- --ignored --nocapture
```

Per adapter the regression test requires exact CPU equality on 25,537
images (507,450,049 pixels): 2,015 automatic catalog cases, 19,451 supported
family/expression/layer combinations with rotating palettes, 93 extreme
family sizes, both axes at every size 64 through 2048 with the other axis
at 64, and eight extra fixtures. This is not the Cartesian product of all
styles and dimensions. Separate tests exercise missing devices, software
policy, budgets, device destruction, timeout and malformed readback.

Local release observations on a warmed pipeline, including upload
and readback for a transparent circular Dragon fixture (one sample each):

| Adapter | 256 square | 1024 square | 2048 square | Different bytes in corpus |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Pro, Metal, macOS 27.2.1 | 0.60 ms | 3.90 ms | 13.77 ms | 0 |
| Radeon RX 9070 XT, RADV GFX1201 | 0.12 ms | 0.91 ms | 3.64 ms | 0 |
| llvmpipe, LLVM 23.1.7 | 0.59 ms | 9.06 ms | 40.53 ms | 0 |

RADV reported a nonconformant test implementation. Windows x86-64 was
compile-checked only. These observations neither predict throughput nor
establish bit identity for other inputs, drivers or devices.
