# SVOD Plugin Protocol

The versioned gRPC wire contract for communication between the SVOD dynamic-plugin host and native integration binaries. This crate generates Rust client and server bindings using Tonic at build time. It does not start a process or implement application operations.

- Wire namespace: `svod.plugin.v3`
- Wire version: `3`
- Rust crate version: `0.2.0` (independent of the wire version)
- Canonical schema: [plugin.proto](proto/svod/plugin/v3/plugin.proto)

## Integrate

Place this repository alongside the Rust application and add:

```toml
svod-plugin-protocol = { version = "0.2", path = "../svod-plugin-protocol" }
```

Use the generated types under `svod_plugin_protocol::v3` and the constants in the crate root. Rust implementers should normally also use [svod-plugin-sdk](https://github.com/svod-platform/svod-plugin-sdk), which manages Unix sockets, readiness, limits and request metadata.

| Service | When to implement or call |
|---|---|
| `Plugin` | Every plugin: identity, configuration, readiness, read-only named queries. |
| `QueryBatch` | Optional read-only streaming results for batches of query arguments. |
| `ObjectStore` | Optional binary-object service. |
| `Handlers` | Commands, jobs and event subscriptions declared in a manifest. |
| `Host` | Optional callbacks issued by the host for a specific in-flight call. |

## Development

Use Rust stable (edition 2024) and `protoc` on PATH. The build script compiles the checked-in schema; no external SVOD sibling crate is needed here.

```sh
cargo test --locked
cargo doc --no-deps --locked
```

See the [wire contract and compatibility guide](docs/guide.md) for lifecycle order, limits, example payloads, callback security and named protocol operations.

See the [SVOD workspace setup and dependency map](https://github.com/svod-platform/.github/blob/main/docs/workspace.md) for the full source checkout.

## License

Licensed under the [Apache License 2.0](LICENSE). See [NOTICE](NOTICE) for attribution.

Applications built on SVOD may optionally include the attribution **Powered by SVOD**.
