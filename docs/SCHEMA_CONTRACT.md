# Rendering Request V1

Use the separate `hashavatar-schema` package for transport-neutral rendering
requests. The Rust type is `AvatarRequestDocumentV1`. Its wire version is
independent of the Cargo version. The [complete example](../crates/hashavatar-schema/schema/example-v1.json)
and [JSON Schema](../crates/hashavatar-schema/schema/request-v1.json) are packaged
with the adapter. See also the [minimal consumer](../crates/hashavatar-schema/examples/service.rs).

## Wire Fields

One UTF-8 JSON object, up to 12,288 bytes including whitespace. All fields
are required exactly once. Field order is irrelevant. Unknown, duplicate
(including escaped equivalents), missing, null, mistyped and trailing data
are rejected. There are no aliases, implicit defaults or numeric catalog
selectors. Enum labels are the exact case-sensitive ASCII names in the schema.

| Field | Accepted value |
| --- | --- |
| `version` | Integer `1` |
| `catalog` | Exact value of `hashavatar_core::CATALOG_CONTRACT_ID` |
| `renderer` | Exact value of `hashavatar_core::RENDER_CONTRACT_ID` (the approved artwork) |
| `tenant`, `style_version` | Each 0 to 128 decoded UTF-8 bytes; these are identity namespaces, not authorization or wire versions |
| `identity` | 0 to 1024 decoded UTF-8 bytes; use a public pseudonym |
| `width`, `height` | Integers from 64 through 2048, not strings or floats |
| `style_seed` | Decimal string from `"0"` to `"18446744073709551615"`, no signs or extra leading zeros; avoids JavaScript integer rounding |
| `kind`, `background`, `shape` | Core family, background and frame labels |
| `policy` | `strict` or `automatic-fallback` |
| `layers` | The string `automatic`, or an object containing exactly `palette`, `expression` and `accessories` |

Explicit layers require two catalog labels and an array of zero to four
accessory labels. The adapter never silently changes automatic selection
to explicit selection. Layer selection and compatibility policy are separate.
Strict preparation rejects incompatible combinations, including duplicate
slots. Explicit fallback uses the [core policy](LAYERED_STYLE_CONTRACT.md)
and exposes changes in the layout report. Text is not trimmed, normalized
or case-folded. For arbitrary non-UTF-8 identifiers use core directly.

## Application Integration

A website can retain its own query validation, choose its tenant and convert
an already typed style without serializing an intermediate JSON document:

```rust
use hashavatar_schema::{AvatarRequestDocumentV1, AvatarStyle};

let style = AvatarStyle::default();
let request = AvatarRequestDocumentV1::with_namespace(
    128, 128, 0, "site", "theme-v1", "public-user", style,
)?;
assert!(request.matches_namespace("site", "theme-v1"));
let avatar = request.prepare()?;
assert_eq!(avatar.width(), 128);
# Ok::<(), hashavatar_schema::AvatarError>(())
```

`into_request()` and `AvatarRequest::try_from(document)` consume the document
and call core's namespace constructor. Only `prepare()` resolves the style
and validates the scene. The resulting prepared value is shared with the
facade and formats crate. No output codec, URL, storage key, authentication,
HTTP status or rate limit belongs in this document. Do not use a client-supplied
tenant as authority. Use `matches_namespace` to compare both namespace fields
against application-selected values before preparation. This is exact text
matching, not authentication. Enforce service-specific identity, namespace, dimension
and concurrency policies before rendering.

## Bounds And Lifetimes

- The default typed API uses `no_std + alloc`. It retains up to 1280 bytes
  of decoded text in three `sanitization::SecretString` values allocated after
  checking each byte limit. They are cleared on drop. Debug omits input text;
  serialization deliberately includes it. Caller buffers, parser scratch,
  error messages from third-party deserializers and exported bytes are not
  covered by the document's cleanup.
- The optional `serde` feature includes the JSON codec. Bound incoming bytes
  at the transport before buffering, then use `from_json` on the original
  bytes. It checks size before parsing, uses bounded string visitors and a
  fixed accessory stack, and returns redacted `JsonError` variants. The parser
  can allocate temporary buffers for escaped strings. The byte limit is not
  a ceiling on total process memory or a guarantee against allocator abort.
- Generic Serde input is intended for JSON-like self-describing maps. Callers
  must bound the source themselves. A pre-parsed map may already have lost
  duplicate keys. Never validate a reserialized map in place of original bytes.
- The separate `json-schema` feature embeds a static Draft 2020-12 snapshot
  without enabling Serde. It describes structure, not full admission: JSON
  Schema counts characters rather than UTF-8 bytes and cannot recover duplicate
  fields or numeric spelling. The adapter checks these, the full u64 range,
  and raw size. Core checks semantic compatibility.

## Compatibility

V1 has a closed field set. Adding even optional fields, changing meanings,
accepting a new catalog or renderer ID, or changing bounds requires a new
wire version and separate fixtures. Do not infer the version from a crate
release or use arbitrary JSON bytes as an asset key. Use the prepared key.
The schema snapshot is part of the 2.0 contract.

Run `scripts/check_schema.sh` for the four feature profiles, isolated
dependency graphs, snapshot and conversion tests, and service example.
