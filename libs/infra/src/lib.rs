#![forbid(unsafe_code)]
//! Deterministic infrastructure adapters for tests and local development.
//!
//! This crate depends only on `rclone-domain`: no network client, no secret
//! storage and no filesystem writes are performed here.

pub mod fake;

pub use fake::{FakeStatus, FakeStatusSource};
