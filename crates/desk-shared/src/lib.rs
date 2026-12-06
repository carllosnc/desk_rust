//! Shared infrastructure for Desk Rust: persistent settings and localization.

pub mod i18n;
pub mod settings;

pub use i18n::Strings;
pub use settings::{AppSettings, SettingsStore};
