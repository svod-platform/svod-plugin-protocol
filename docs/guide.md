# Wire contract and compatibility

## Lifecycle

```mermaid
sequenceDiagram
    participant H as Host
    participant P as Plugin process
    H->>P: Plugin/Handshake
    P-->>H: package, version, protocol 3, hot_reload
    H->>P: Plugin/Configure (connection, JSON)
    H->>P: Plugin/Health
    P-->>H: ready = true
    H->>P: Plugin/Query (name, variant, version, args_json)
    P-->>H: rows_json
```

The host starts the process, validates its identity before sending settings, and does not treat the connection as ready until configuration and health succeed. `Configure` is once per process; `Reconfigure` is optional and its increasing sequence must be enforced atomically. `SettingsSchema` returns JSON Schema constraints, never the active secret values. For v3, the numeric handshake value is 3, as enforced by `PROTOCOL_VERSION` in [lib.rs](../src/lib.rs) and the SDK. The old inline "Must be 2" comment in `HandshakeResponse` is stale.

## Wire encoding example

For a declared query named `records`, variant `list`, version 1, construct:
```rust
use svod_plugin_protocol::v3::{QueryRequest, QueryResponse};

let request = QueryRequest {
    name: "records".into(),
    variant: "list".into(),
    version: 1,
    args_json: b"{}".to_vec(),
};
let response = QueryResponse {
    rows_json: br#"[{"label":"Sample"}]"#.to_vec(),
};
```

Here `bytes` fields hold UTF-8 encoded JSON, not textual base64 on the actual binary protobuf wire. JSON objects and arrays have separate semantics; return `[]` for no query rows, not `null`. Host callbacks require the live metadata token, and may not be invoked outside the scope of the request that issued it.

## Protocol limits and extensions

| Limit | Value |
|---|---|
| Maximum serialized message | 1 MiB, excluding gRPC framing. |
| Embedded UI document | 512 KiB UTF-8 HTML, nonblank. |
| Query batch size | 16 argument objects. |

`Plugin/Query` and `QueryBatch/QueryMany` are read-only. Write actions use the relevant service and authorization. `StoreRequest.Action` also defines `READ_JSON` (key lookup or ordered bucket scan) and `WRITE_JSON` (JSON action array). The Rust crate exposes [JsonWrite](../src/lib.rs) as the common action representation, including check, put, delete and bucket/snapshot operations. These actions are host-mediated; declaring them here does not grant permission to use them.

Compatibility requires matching namespace, handshake version, manifest contract versions, and message semantics. Do not assume matching Cargo minor versions alone establish interoperability. For additions, retain field-number meanings and treat unknown operations conservatively; rebuild v2-name binaries for v3. Custom service implementers should consult the actual [protobuf definition](../proto/svod/plugin/v3/plugin.proto), not copy handwritten generated bindings.

The reference below covers the service-specific payloads and versioning rules.

## Reference

Versioned gRPC contract for communication between the host and the integration process.

The client and server are generated with `tonic` from [plugin.proto](../proto/svod/plugin/v3/plugin.proto). Import types from `svod_plugin_protocol::v3`. The host and plugin must use the `svod.plugin.v3` namespace and version `3` in `Handshake`. Before sending settings, the host checks the protocol version, package, and release version. Message limit: 1 MiB. The `ObjectStore` service adds Put, Get, Head, and Delete operations for packages with `object_store: true`.

The `QueryBatch` service is available for packages with `query_batch: true` in the manifest. The host passes up to 16 argument sets for one variant. The service returns exactly one result per set in the stream, in request order. For missing rows, return `rows_json` with `[]`; for an error on one set, return `failed: true`. The limit per stream item is 1 MiB. Declaring the service does not change `Plugin/Query`, `Handshake`, or the protocol version.

`Handshake` may include `embedded_ui`, a nonblank UTF-8 HTML document of at most 512 KiB. Omit the field for plugins without a UI. The host checks it before sending settings and keeps it with that connection's process. It does not load UI from the package filesystem.

## Calls to the host

For plugins with callbacks, `Host` listens on a separate Unix socket specified by `SVOD_HOST_SOCKET`. The host passes `x-svod-call` in the `Handle` metadata, and also in `Query` and `QueryMany` when granting callback permissions. Copy the value into the metadata of the callback RPC on the same connection. After the original RPC responds, is cancelled, or times out, the host stops accepting new calls with this value. Do not store it in logs or in a job. A plugin that only responds to requests does not need the callback socket or token.

- `Invoke` takes an import alias and a `QueryRequest`. The host resolves the binding, checks the query export and intersects the service's grants with the caller's. Existing fixed `services.consumes` calls remain user-scoped. The response is the same as for `Plugin/Query`.
- `Operation` uses the same invocation token. `LIST_PROVIDERS` and `LIST_OPERATIONS` accept `{}`. `DESCRIBE` takes `connection` (alias), `name` and `version`; `VALIDATE` adds `payload`. `DRY_RUN`, `EXECUTE` and `SUBMIT` also take `idempotency_key`. `GET_RUN` and `CANCEL` accept an `id` returned by `SUBMIT`. Read-only handlers cannot issue writes. The host rejects undeclared imports, changed revisions and operations that require human confirmation. The response in `DeliveryResult.result_json` is JSON. Recompile custom Rust implementations of `Host` with the new `operation` method. Rebuild binaries that use the v2 service names before upgrading the host.
- `Workflow` is available only when `services.workflow: true`. `SCOPE` returns opaque `owner` and `access` values for the current call. The user's command also allows `DESCRIBE`, `QUERY`, `VALIDATE_GRAPHQL`, `GRAPHQL`, `CHECK_SINK` and `WRITE`. `input_json` contains one object; `DeliveryResult.result_json` contains the response. When writing, pass the returned `access` along with `connection`, `command`, `payload`. The host revalidates the context. Servers that manually implement the Rust `Host` trait need to add the `workflow` method; existing gRPC clients are not required to call it.
- `Store` works only with installation collections. `GET` returns one record or an empty list. `LIST` returns records in ascending key order; to continue, pass `next_after` as `after`. An empty `next_after` means the end. `PUT` replaces the entire value; `DELETE` removes the record by key.
- For `Enqueue`, pass the job name and JSON, leaving `version` and `idempotency_key` unset. `Publish` accepts only events from `events.publishes`: pass the type in `name`, a positive version in `version`, and the retry key in `idempotency_key`. `Receipt.id` confirms receipt, not handler completion.

A plugin with commands, jobs, or subscriptions serves `Handlers` on its regular socket. At startup, the host checks the manifest against the response from `Handlers/Describe`. In `HandlerList.topics`, specify the handler names from `events.subscribes`. Calling `Describe` does not grant callback permissions.

In `Handlers/Handle`, the `Delivery.kind` field distinguishes `COMMAND`, `JOB`, and `EVENT`, while `Delivery.name` identifies the handler. For `EVENT`, `topic` must be non-empty and `version` positive. `depth` is zero for the original publication and increases along the event chain. On redelivery, `Delivery.id` remains unchanged. `DeliveryResult.result_json` must contain JSON, for example `null`. `Query` and `QueryMany` cannot enqueue jobs, publish events, or modify collections.
