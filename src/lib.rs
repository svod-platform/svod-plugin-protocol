pub mod v1 {
    tonic::include_proto!("asoc.plugin.v1");
}

pub const SOCKET_ENV: &str = "ASOC_PLUGIN_SOCKET";
pub const PROTOCOL_VERSION: u32 = 1;
pub const MAX_MESSAGE_BYTES: usize = 1024 * 1024;
