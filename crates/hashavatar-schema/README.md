<p align="center">
  <b>Versioned rendering requests for Hashavatar.</b><br>
  Strict version and catalog IDs, bounded inputs, and optional JSON support.
</p>

<div align="center">
  <a href="https://github.com/valkyoth/hashavatar">Hashavatar</a>
  |
  <a href="https://docs.rs/hashavatar-schema">Docs.rs</a>
  |
  <a href="https://github.com/valkyoth/hashavatar/blob/main/docs/CURRENT_STATUS.md">Current Status</a>
  |
  <a href="https://github.com/valkyoth/hashavatar/blob/main/docs/SECURITY_CONTROLS.md">Security Controls</a>
</div>

<br>

<p align="center">
  <a href="https://github.com/valkyoth/hashavatar">
    <img src="https://raw.githubusercontent.com/valkyoth/hashavatar/main/.github/images/hashavatar.webp" alt="hashavatar Rust crate overview">
  </a>
</p>

# hashavatar-schema

Share a bounded rendering request between applications without sharing routes,
query syntax, or server policy. For rendering alone use the `hashavatar` facade.
Use `hashavatar` directly when a wire document is not needed.

```toml
[dependencies]
hashavatar-schema = { version = "2.0.0", features = ["serde", "json-schema"] }
```

## Round Trip

```rust
use hashavatar_schema::{AvatarRequestDocumentV1, AvatarStyle};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doc = AvatarRequestDocumentV1::new(96, 96, 7, "public-user", AvatarStyle::default())?;
    let json = doc.to_json()?;
    let request = AvatarRequestDocumentV1::from_json(json.as_bytes())?;
    let prepared = request.prepare()?;
    assert_eq!(prepared.scene_report().rgba_bytes(), 96 * 96 * 4);
    Ok(())
}
```

## Features

| Feature | Behavior |
| --- | --- |
| None (default) | Typed V1 document, `into_request()`, and `prepare()` using the canonical core |
| `serde` | Serde for JSON objects, `from_json` and `to_json` |
| `json-schema` | `JSON_SCHEMA_V1` as a static string, without a parser dependency |

All profiles use `no_std + alloc`. No codec, HTTP library or runtime is required.
The document binds explicit catalog, renderer, tenant and style-version values.
Core preparation resolves layers and derives the same key as a direct request.

## Input Boundary

Pass the original bytes to `from_json`. It checks a 12 KiB limit before
parsing and rejects unknown, duplicate and missing fields. Bound the body
before buffering it. Generic Serde does not enforce the raw input limit.
A successful parse does not guarantee layer compatibility: handle errors
from `prepare()`. A service must authorize tenant choices independently. Use
`matches_namespace` to check the requested pair against allowed values.

**Serialization includes identity and namespace text.** Use a public
pseudonym. Debug is redacted, but caller buffers and JSON are not wiped.

See the [example document](https://github.com/valkyoth/hashavatar/blob/main/crates/hashavatar-schema/schema/example-v1.json),
[service example](https://github.com/valkyoth/hashavatar/blob/main/crates/hashavatar-schema/examples/service.rs),
[V1 contract](https://github.com/valkyoth/hashavatar/blob/main/docs/SCHEMA_CONTRACT.md),
[roadmap](https://github.com/valkyoth/hashavatar/blob/main/docs/PLAN_TOWARDS_2.0.md)
and [security policy](https://github.com/valkyoth/hashavatar/blob/main/SECURITY.md).

## License

Licensed under either Apache-2.0 or MIT, at your option.
