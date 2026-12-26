# Caller Storage Contract

`hashavatar-heapless` depends only on `hashavatar-core` with default features
disabled and `heapless` enabled. The adapter provides const-initialized
`Storage<COMMANDS, PATHS>`. Its `Workspace` alias provides **64 command and
8 path slots** plus `RasterScratch`. A command contains its paints. A path
contains up to 48 lowered points. Transforms are resolved during compilation
without an external transform buffer. A single scratch value includes eight
clip levels, eight opacity levels and one path scanline cache. The renderer
does not read a clock, entropy source, filesystem or other OS input or spawn
threads. Slots are opaque, not a graphics API or
a serialized layout. Both storage modes use the same validated compiler,
canonical CPU executor, public keys, layout decisions, and SVG writer.

## Budget

Use `Storage::<C, P>::BYTES` on the actual target. Budget additional space
for the request, returned borrow, stack frames, and output. A tightly packed
RGBA8 surface needs `width * height * 4` bytes: 16 KiB at 64 square, 16 MiB
at 2048 square. A padded surface needs at least
`(height - 1) * stride + width * 4` bytes. Do not put large buffers on a
small stack. Streaming SVG requires a caller-owned sink, not a pixel buffer.

`family_capacity(kind)` returns the following independent high-water marks
for the frozen catalog. The catalog matrix checks each admitted layer set
with a maximum-cost background and path frame, then checks these bounds
across the full explicit-style render matrix. For dynamic sizes,
`request.storage_requirements()` counts the exact slots and tight pixel bytes
in an optional extra compiler pass. It does not validate the final scene;
handle the result of `prepare_in()` even with enough capacity. A full
workspace needs no sizing pass.

| Family | Commands | Paths |
| --- | ---: | ---: |
| cat | 64 | 8 |
| dog | 55 | 8 |
| robot | 54 | 8 |
| fox | 60 | 8 |
| alien | 53 | 8 |
| monster | 55 | 8 |
| ghost | 63 | 8 |
| slime | 60 | 8 |
| bird | 56 | 8 |
| wizard | 57 | 8 |
| skull | 51 | 8 |
| paws | 37 | 1 |
| planet | 26 | 4 |
| rocket | 28 | 4 |
| mushroom | 24 | 2 |
| cactus | 32 | 2 |
| frog | 57 | 8 |
| panda | 56 | 8 |
| cupcake | 35 | 2 |
| pizza | 29 | 3 |
| icecream | 33 | 1 |
| octopus | 64 | 8 |
| knight | 56 | 8 |
| bear | 54 | 8 |
| penguin | 59 | 8 |
| dragon | 58 | 8 |
| ninja | 52 | 8 |
| astronaut | 57 | 8 |
| diamond | 24 | 2 |
| coffee-cup | 27 | 5 |
| shield | 22 | 5 |

## Failure And Reuse

- `prepare_in` accepts initialized `CommandSlot` and `PathSlot` slices and
  exclusive scratch. Insufficient slots return `SceneCapacityExceeded`
  with both exact required and available counts. Partial slots may change;
  no incomplete scene is executable. Oversizing does not lift core limits.
- A prepared scene borrows workspace memory, not the request. Reuse it for
  raster and SVG. Scratch resets before raster execution. Once the borrow
  ends, storage is reusable after success, errors or unwinding.
- `render_rgba_into` rejects a short destination with `PixelCapacityExceeded`.
  Unused bytes and row padding are preserved. A wrong surface is rejected
  before writes. After execution starts follow the [failure contract](FAILURE_CONTRACT.md).
- There is no allocation fallback. Caller-owned storage is not wiped and
  may retain public visual data. A caller's writer can itself allocate.
  Enabling the facade, formats, or core defaults elsewhere can unify features
  and require a global allocator in that binary.

## Verification

Run the following separately from the unified workspace build:

```sh
scripts/check_heapless.sh
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown
scripts/check_heapless.sh thumbv7em-none-eabihf
scripts/check_heapless.sh wasm32-unknown-unknown
cargo test --release --test catalog_matrix -- --include-ignored
```

The host counter measures allocations, reallocations and frees for all
families, including identity construction, sizing, rejection, raster and
streamed SVG. Bare-metal and Wasm probes link without an allocator; these
are not on-device execution or stack-usage measurements. See also the
[bounded proofs](KANI.md) and [adapter examples](../crates/hashavatar-heapless/README.md).
