//! Infrastructure adapters for the rclone remote-control API.
//!
//! No connected network client lives here yet: this module hosts the pure payload
//! decoders, an in-memory [`InMemoryRcClient`] placeholder for the port and a
//! stubbed [`HttpRcClient`] whose transport lands later.
//! Decoders translate RC status shapes into the domain model.

pub mod auth;
pub mod client;
pub mod contract;
pub mod http_client;
pub mod preflight;

pub use auth::FileAuthProvider;
pub use client::InMemoryRcClient;
pub use contract::{parse_contract, parse_fork, parse_upstream, RcContractConfig};
pub use http_client::HttpRcClient;
pub use preflight::{
    classify_credential_bytes, diagnose_credential, effective_credential_root,
    write_credential_no_clobber, CredentialCheck, CredentialWriteError,
};
pub use rclone_domain::RemoteConfig;
