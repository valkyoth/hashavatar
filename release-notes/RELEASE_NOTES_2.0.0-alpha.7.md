# Hashavatar 2.0.0-alpha.7: Versioned Rendering Requests

Source-only implementation stop. No tag or crates.io publication.

## What's New

The optional `hashavatar-schema` crate shares one V1 rendering document
between Rust applications and JSON clients. It binds the catalog, renderer,
identity namespace, dimensions, style seed, family, background, shape,
layer selection and resolution policy. Core remains the only style resolver.
The new `AvatarStyle::is_automatic()` preserves the selection mode.

- No default features: typed `no_std + alloc` document and conversion.
- `serde`: JSON parsing, serialization and Serde traits. Pass original
  bytes to `from_json` for the 12 KiB limit and duplicate-key detection.
- `json-schema`: a static schema snapshot independent of the JSON parser.

Serialization includes identity and namespace text. Prefer public pseudonyms.
Authorize tenant choices in the application. Parsing does not guarantee
layer compatibility: use `prepare()` and handle its typed errors.

## Integration

Use the local facade at `2.0.0-alpha.7` and companions at `0.1.0-alpha.7`.
No change is required for consumers that do not exchange documents. Artwork,
asset keys and codec defaults are unchanged. Rust 1.90 remains the MSRV.
The heapless documentation now distinguishes sizing from scene validation.

See the [V1 contract](../docs/SCHEMA_CONTRACT.md),
[example request](../crates/hashavatar-schema/schema/example-v1.json)
and [minimal consumer](../crates/hashavatar-schema/examples/service.rs).

## Verification

Coverage includes all schema feature combinations, malformed and oversized
inputs, duplicate keys, round trips, schema/catalog alignment and canonical
rendering parity. Packaged trials exercised an independent Rust 1.90 consumer
and a temporary website copy using a V1 JSON round trip. External checks are
separate from these local trials.
