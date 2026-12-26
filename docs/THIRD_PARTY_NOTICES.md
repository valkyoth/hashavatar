# Third-Party Notices

Hashavatar alpha.10 uses third-party Rust crates for sensitive-memory cleanup,
SHA-512 hashing, established image encoding, optional Serde/JSON request
conversion, optional Metal and Vulkan rendering, and development-only XML parsing
and allocation instrumentation (`stats_alloc`).
The optional `image` dependency is isolated in `hashavatar-formats`, has
default features disabled, and admits only the selected WebP, PNG, JPEG, and
GIF codec paths. Optional AVIF uses Heifer and its AV1, HEVC, core and
ISOBMFF companion crates (`MIT OR Apache-2.0`); see the
[dependency review](AVIF_ADMISSION.md). Hashavatar does not copy source from `imageproc`, external
avatar generators, or art packs.

The opt-in GPU graph includes libloading 0.8.9 (ISC) through wgpu-hal.
See the [packaged notice](../crates/hashavatar-gpu/THIRD_PARTY_NOTICES.md)
and [GPU provider boundary](GPU_CONTRACT.md#provider-boundary).

The complete resolved dependency and license inventory is generated from
`Cargo.lock` by `cargo deny`, `cargo audit`, and the pinned SBOM tool. Package
licenses remain their upstream licenses; Hashavatar first-party source is
licensed under `MIT OR Apache-2.0`.
