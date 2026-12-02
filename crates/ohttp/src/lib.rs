//! Clients for services behind Oblivious HTTP (RFC 9458).

#![cfg_attr(all(coverage_nightly, test), feature(coverage_attribute))]

pub use ohttp_client::{KeyConfig, OhttpRequest, Url, parse_key_config};

pub mod mailbox_api;
