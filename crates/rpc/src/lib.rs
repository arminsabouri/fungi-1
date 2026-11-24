//! Cap'n Proto RPC between a daemon and its clients, over a Unix socket. The interface is
//! `schema/rpc.capnp`.

#![cfg_attr(coverage_nightly, feature(coverage_attribute))]

#[cfg_attr(coverage_nightly, coverage(off))]
pub mod rpc_capnp {
    include!(concat!(env!("OUT_DIR"), "/rpc_capnp.rs"));
}
