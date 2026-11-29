#![forbid(unsafe_code)]
//! Deterministic infrastructure adapters for tests and local development.
//!
//! This crate depends only on `rclone-domain`: no network client, no secret
//! storage and no filesystem writes are performed here.

pub mod fake;
pub mod rc;

pub use fake::{FakeStatus, FakeStatusSource};
pub use rc::contract::{parse_contract, parse_fork, parse_upstream, RcContractConfig};
