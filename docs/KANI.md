# Kani Proofs

Kani provides bounded model checking for small arithmetic and admission
contracts in `hashavatar-core`. These proofs complement tests and fuzzing; they
are not whole-crate formal verification and do not prove SHA-512 internals.

- Source: `crates/hashavatar-core/src/kani_proofs.rs`
- Current admitted harness count: `11`.
- Pinned tool: `cargo-kani 0.69.0`
- Toolchain: Rust `1.90.0-x86_64-unknown-linux-gnu`

The harnesses cover exact dimension admission, Q16.16 unit conversion,
bounded fixed-point interpolation, pixel-center rounding, exact RGBA resource
accounting, source-over canonicalization, opacity multiplication bounds,
catalog byte-selection bounds, and fail-closed accessory-stack capacity.
The heapless harnesses check exact slot admission for zero to two available
slots with byte-sized required counts, and bounded path-index advancement
with an arbitrary starting count. They run with core defaults disabled and
`heapless` enabled.

The proof script prefers the workspace installation in `target/tools` and
falls back to `cargo kani`. To install the pinned verifier alongside the
version used by the 1.3 branch, run these commands from the workspace root.

```bash
cargo install --locked --root target/tools kani-verifier --version 0.69.0
target/tools/bin/cargo-kani kani setup
```

Run opportunistically:

```bash
scripts/check_kani.sh
```

Run as required release evidence:

```bash
scripts/check_kani.sh --required
```

The explicit harness list keeps verification bounded and reviewable. Catalog art
quality, SVG parser behavior, allocator failures, crypto implementation
internals, and complete raster loops remain covered by other evidence rather
than claimed as Kani proofs.
