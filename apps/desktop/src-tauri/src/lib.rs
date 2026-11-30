#![forbid(unsafe_code)]
//! Read-only Tauri bridge for the canonical status pipeline.

pub mod commands;
pub mod dto;
pub mod state;

pub use commands::status::query_status_impl;
pub use dto::StatusDto;
pub use state::{AppState, ErasedStatusSource};
