# Dependency Policy

Hashavatar 2.0.0 keeps canonical rendering dependencies limited to identity derivation
and cleanup, while codec dependencies live behind the formats boundary:

- `sanitization` `2.2.2` supplies bounded secret containers and drop cleanup.
- `sanitization-crypto-interop` `2.2.2` supplies SHA-512 with reviewed hasher
  cleanup through upstream `sha2` hooks in allocating builds.
- `sha2` `0.11.3` with defaults off and `zeroize` enabled supplies the same
  SHA-512 directly without `alloc`; the interop feature otherwise enables it.
- `serde` `1.0.230` (derive) and `serde_json` `1.0.157` (alloc) are optional
  dependencies only of `hashavatar-schema`. Both disable default features.
  The typed adapter uses core without defaults and `sanitization` with alloc.
  The static `json-schema` snapshot adds no dependency.
- `stats_alloc` `0.1.10` checks reusable buffer growth in core and allocation
  counts in the heapless companion. It is not linked by library consumers.
- `roxmltree` `0.21.3` is dev-only in `hashavatar-core` for parser-backed SVG
  tests and is also used by the separate fuzz package.
- `heifer` `=1.10.0` is optional in `hashavatar-formats`, with defaults off
  and only `avif-encoder` requested. See [AVIF admission](AVIF_ADMISSION.md).
- `image` `0.25.10` is optional and direct only in `hashavatar-formats`.
  Default features are disabled; WebP, PNG, JPEG, and GIF activate only their
  corresponding image-rs feature and transitive codec.

`hashavatar-core` and the no-default facade have no runtime dependency on
`image`, codecs, `rand`, Serde, JSON, web frameworks, async runtimes, network
clients, GPU libraries, or filesystem helpers. Raster storage and geometry
execution are first-party safe Rust.

## Admission Rules

- Prefer the latest compatible stable dependency release.
- Verify maintenance state, docs, advisories, default features, transitive
  growth, MSRV, and license compatibility before admission.
- Keep optional capabilities in the package that owns their policy boundary.
- Direct workspace dependencies must use their local member paths and
  external dependencies must use crates.io. Both the main and fuzz policies
  reject unknown registries, Git sources and yanked versions. Unmaintained
  and unsound advisory checks include transitive dependencies.
- `scripts/validate-dependencies.sh` rejects patches and replacements in
  the two workspace manifests. It also rejects source tables, path overrides,
  patches, replacements and includes in their `.cargo/config` and
  `.cargo/config.toml` files. It checks both locked, all-feature dependency
  graphs against the expected local manifests and crates.io. Use a trusted
  build environment: parent directories, Cargo home and environment settings
  are outside this repository policy.
- Do not add web or service infrastructure to reusable crates.
- Run `cargo update`, `cargo audit`, `cargo deny check`, and `cargo outdated`
  when available before stable releases.
- Add tests for every newly enabled dependency path.

The `hashavatar-core` default is `alloc`. The independent `heapless` feature
exposes caller slots. `hashavatar-heapless` enables only that feature. The `kani` feature reserves
verifier configuration and adds no runtime dependency. `hashavatar-formats`
and the facade default to WebP only; every other established format is opt-in.
AVIF is included in `all-formats`, never the defaults. The optional
`hashavatar-gpu` planner depends only on core with `backend-v1`. The native
`metal` (macOS) and `vulkan` (Linux and Windows) features add wgpu `=31.0.1`, pollster `=1.0.3` and sanitization
with alloc. See the [provider boundary](GPU_CONTRACT.md#provider-boundary)
for unsafe and driver scope, package growth, the ISC notice and the two
additional version-specific duplicate exceptions.

`scripts/check_gpu.sh`, `scripts/check_schema.sh`, `scripts/check_heapless.sh`, `scripts/validate-dependencies.sh`, and `scripts/check_format_features.sh`
enforce the current package and per-format graphs.

CI audits the default and all-feature workspace graphs. The PNG graph needs
both `miniz_oxide 0.8.9` (via `png`) and 0.9 (via `flate2`). The duplicate
exception in `deny.toml` is scoped to 0.8.9 until those requirements align.
