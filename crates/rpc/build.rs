fn main() {
    capnpc::CompilerCommand::new()
        .src_prefix("schema")
        .file("schema/rpc.capnp")
        .run()
        .expect("compiling schema/rpc.capnp needs the capnp tool");
}
