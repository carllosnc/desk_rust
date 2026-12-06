//! Pure domain models, errors, and state primitives for Desk Rust.
//!
//! This crate is strictly UI-agnostic and must never depend on `gpui` or OS windowing crates.

pub mod error;
pub mod state;

pub use error::{DeskError, Result};
pub use state::{AppInfo, AppState, Language};
