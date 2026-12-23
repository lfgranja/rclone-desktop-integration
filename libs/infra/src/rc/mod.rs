//! Infrastructure adapters for the rclone remote-control API.
//!
//! No connected network client lives here yet: this module hosts the pure payload
//! decoders, an in-memory [`InMemoryRcClient`] placeholder for the port and a
//! stubbed [`HttpRcClient`] whose transport lands later.
//! Decoders translate RC status shapes into the domain model.

pub mod auth;
pub mod client;
pub mod contract;
pub mod daemon;
pub mod http_client;
pub mod preflight;
pub mod provision;

pub use auth::FileAuthProvider;
pub use client::InMemoryRcClient;
pub use contract::{parse_contract, parse_fork, parse_upstream, RcContractConfig};
pub use daemon::{unit_content, SystemdUserDaemon, UNIT_NAME};
pub use http_client::{HttpRcClient, RC_IO_TIMEOUT_MS};
pub use preflight::{
    classify_credential_bytes, diagnose_credential, effective_credential_root,
    write_credential_no_clobber, CredentialCheck, CredentialWriteError,
};
pub use provision::{
    binary_in_dirs, extract_binary, find_binary, per_user_binary_path, provisioned_binary,
    sha256_hex, verify_sha256, PinnedProvisioner, PINNED_SHA256, PINNED_VERSION,
};
pub use rclone_domain::RemoteConfig;
