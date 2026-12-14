fn main() -> std::io::Result<()> {
    const PROTO: &str = "proto/asoc/plugin/v1/plugin.proto";
    println!("cargo:rerun-if-changed={PROTO}");
    tonic_prost_build::compile_protos(PROTO)
}
