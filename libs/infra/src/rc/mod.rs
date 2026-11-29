//! Infrastructure adapters for the rclone remote-control API.
//!
//! No network client lives here yet: this module currently hosts the pure
//! payload decoders that translate RC status shapes into the domain model.

pub mod auth;
pub mod contract;

pub use auth::FileAuthProvider;
pub use contract::{parse_contract, parse_fork, parse_upstream, RcContractConfig};
