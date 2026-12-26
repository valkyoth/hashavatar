# GPU backend contract

Alpha.9 adds **inspection and preflight only**. The independent
[hashavatar-gpu](../crates/hashavatar-gpu/README.md) crate consumes
`hashavatar-core` with defaults off and `backend-v1` enabled. No facade or
codec feature enables the companion. Cargo may unify core features when an
application deliberately adds both dependencies. This does not start a GPU
runtime. No library here opens a device, loads a driver, compiles shaders,
allocates GPU memory, or submits commands.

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

## Provider trial

A temporary Rust 1.90 consumer outside the workspace used wgpu 31.0.1 with
defaults off and `std`, `vulkan`, `wgsl` enabled. The packaged planner
accepted the granted limits of a Radeon RX 9070 XT and, with explicit
software permission, llvmpipe for a 2048-square request. Denying software
rejected llvmpipe. With Vulkan drivers disabled, the consumer observed
`NoAdapter`. Translator support was simulated; no shader executed. RADV
reported a nonconformant test implementation. These checks do not establish
performance, hardware conformance or rendered pixel equivalence.

The standalone provider graph **did not pass** the workspace policy:
`libloading 0.8.9` declares ISC, outside the allowlist, and the graph
contained multiple versions of `hashbrown` and `syn`. Neither wgpu nor its
driver stack is admitted. No license or duplicate-version exception was
added. The alpha.9 planner archive was approximately 13.4 KiB compressed;
no registry packages were added to either lockfile.

## Execution gate

Before alpha.10 can execute work, review the selected provider's transitive
dependencies, native calls, driver loading, internal unsafe code, target
support and distribution policy. A safe Rust wrapper does not certify its
driver. Restrict execution to validated commands and reviewed shaders.
Initialize every output and padding byte before exposure, reject partial
results on loss, timeout, submission or mapping failure, and never recycle
resources before completion fences. Cancellation of a host request does
not prove device completion or cleanup. Device memory, driver caches and
physical erasure remain outside first-party guarantees. GPU output will
be noncanonical unless differential evidence establishes otherwise.

Run `scripts/check_gpu.sh` for the isolated dependency and protocol checks.
The normal suite exercises all 2,015 automatic family/background/frame
combinations, extreme dimensions, exact and insufficient limits, unavailable
devices and explicit fallback. CI cross-compiles the planner separately;
it does not require a physical device.
