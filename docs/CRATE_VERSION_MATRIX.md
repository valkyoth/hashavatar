# Crate Version Matrix

The machine-readable release decision is [`release-crates.toml`](../release-crates.toml).

| Package | Current source version | crates.io state | Role |
| --- | --- | --- | --- |
| `hashavatar-core` | `0.1.0-alpha.10` | Source-only; never published for this alpha | Portable canonical renderer, preparation, keys, and reusable RGBA core |
| `hashavatar-formats` | `0.1.0-alpha.10` | Source-only; never published for this alpha | Feature-gated WebP, PNG, JPEG, GIF, and AVIF provider |
| `hashavatar-heapless` | `0.1.0-alpha.10` | Source-only; never published for this alpha | Caller-owned storage without an allocator |
| `hashavatar-schema` | `0.1.0-alpha.10` | Source-only; never published for this alpha | V1 rendering documents, optional Serde and JSON Schema |
| `hashavatar-gpu` | `0.1.0-alpha.10` | Source-only; never published for this alpha | Portable GPU planning and optional native Metal and Vulkan execution |
| `hashavatar` | `2.0.0-alpha.10` | Source-only; crates.io release is `1.3.1` | Recommended facade and default WebP workflow |

Dependencies precede dependants in `publish_order`. Every workspace package
must have an explicit version, change classification, publication decision,
and reason. The release tool rejects `publish = true` for alpha, beta, and RC
versions. Those versions identify implementation-stop commits, not Git tags.

At stable 2.0, changed publishable packages are published in dependency order
only after a signed tag and permanent pentest report exist. Unchanged packages
remain explicit with `change = "unchanged"` and `publish = false`.
