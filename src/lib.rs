pub mod v2 {
    tonic::include_proto!("asoc.plugin.v2");
}

pub const SOCKET_ENV: &str = "ASOC_PLUGIN_SOCKET";
pub const PROTOCOL_VERSION: u32 = 2;
pub const MAX_MESSAGE_BYTES: usize = 1024 * 1024;
pub const MAX_QUERY_BATCH_SIZE: usize = 16;
