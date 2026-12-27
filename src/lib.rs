pub mod v3 {
    tonic::include_proto!("svod.plugin.v3");
}

pub const SOCKET_ENV: &str = "SVOD_PLUGIN_SOCKET";
pub const PROTOCOL_VERSION: u32 = 3;
pub const MAX_MESSAGE_BYTES: usize = 1024 * 1024;
pub const MAX_EMBEDDED_UI_BYTES: usize = 512 * 1024;
pub const MAX_QUERY_BATCH_SIZE: usize = 16;

/// A precondition or mutation in an atomic JSON storage write.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum JsonWrite {
    Check {
        collection: String,
        bucket: String,
        key: String,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "present_json"
        )]
        expected: Option<serde_json::Value>,
    },
    Put {
        collection: String,
        bucket: String,
        key: String,
        value: serde_json::Value,
        index: serde_json::Value,
    },
    Delete {
        collection: String,
        bucket: String,
        key: String,
    },
    Copy {
        collection: String,
        from: String,
        to: String,
    },
    Clear {
        collection: String,
        bucket: String,
    },
    /// A sparse child of an existing bucket; rows fall through to its parent.
    Fork {
        collection: String,
        from: String,
        to: String,
    },
    /// Materialize a deep chain without changing the visible records.
    Compact {
        collection: String,
        bucket: String,
    },
    /// Clear at most one batch from an unreachable bucket.
    Prune {
        collection: String,
        bucket: String,
    },
    /// Replace a snapshot row, storing only its observation marker if unchanged.
    PutSnapshot {
        collection: String,
        bucket: String,
        key: String,
        value: serde_json::Value,
        index: serde_json::Value,
    },
    /// Assert uniqueness of a projection field over active snapshot rows.
    AssertUnique {
        collection: String,
        bucket: String,
        field: String,
    },
}

fn present_json<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<serde_json::Value>, D::Error> {
    serde::Deserialize::deserialize(deserializer).map(Some)
}
