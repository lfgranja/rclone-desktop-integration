//! Infrastructure adapters for the rclone remote-control API.
//!
//! No network client lives here yet: this module hosts the pure payload
//! decoders and an in-memory [`InMemoryRcClient`] placeholder for the port.
//! Decoders translate RC status shapes into the domain model.

pub mod auth;
pub mod client;
pub mod contract;

pub use auth::FileAuthProvider;
pub use client::InMemoryRcClient;
pub use contract::{parse_contract, parse_fork, parse_upstream, RcContractConfig};
