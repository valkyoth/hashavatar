# Contributing

Use the pinned toolchain from `rust-toolchain.toml` and run:

```bash
scripts/checks.sh
```

Keep changes focused, keep every Rust source file at or below 500 lines, and
add tests for public behavior, rendering, parsing, arithmetic, or error changes.
Do not add bundled avatar art, unreviewed binary assets, service dependencies,
or public scene internals.

The [artwork freeze](STABILITY.md#artwork-freeze) applies through 2.0.0.
Preserve the output at `46be99e`. Run the full
[catalog checks](CATALOG_CONTRACT.md#verification) for work on rendering,
storage or style resolution. Fix drift in the implementation rather than
regenerating fingerprints. Document changes to work or allocation bounds.

Root `PENTEST.md` is temporary review input. Resolve each finding, test concrete
bugs, document accepted limitations, delete the scratch report, and retain a
sanitized milestone digest under
[`security/pentest`](../security/pentest/README.md).

The previous major version's maintenance branch accepts serious security and correctness fixes.
Technical feature work targets the 2.0 line on `main`.
