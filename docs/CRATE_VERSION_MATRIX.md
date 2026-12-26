# Crate Version Matrix

The machine-readable release decision is [`release-crates.toml`](../release-crates.toml).

| Package | Target version | Role in distribution | Role |
| --- | --- | --- | --- |
| `hashavatar-core` | `2.0.0` | Companion | Portable canonical renderer, preparation, keys, and reusable RGBA core |
| `hashavatar-formats` | `2.0.0` | Companion | Feature-gated WebP, PNG, JPEG, GIF, and AVIF provider |
| `hashavatar-heapless` | `2.0.0` | Companion | Caller-owned storage without an allocator |
| `hashavatar-schema` | `2.0.0` | Companion | V1 rendering documents, optional Serde and JSON Schema |
| `hashavatar-gpu` | `2.0.0` | Companion | Portable GPU planning and optional native Metal and Vulkan execution |
| `hashavatar` | `2.0.0` | Facade | Recommended facade and default WebP workflow |

All six packages follow one version and publish in the order above. Each
manifest must specify the corresponding dependency versions. The release
plan lists the actual checkout versions, including any testing suffix;
the publisher blocks nonstable uploads. See [release procedure](RELEASE.md).
