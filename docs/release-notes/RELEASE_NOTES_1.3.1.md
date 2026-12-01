# hashavatar 1.3.1

This maintenance release builds with Rust 1.100.1 and supports Rust 1.90.0.
It refreshes the crate and fuzz lockfiles, including the optional BLAKE3 and
XXH3 backends, palette conversion, and the sanitization dependencies.

GitHub CI runs the feature and MSRV checks on `release/1.3` with updated
action pins. The five bounded Kani proofs use verifier 0.68.0.
