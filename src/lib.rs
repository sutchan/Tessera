//! Tessera core: a fast, dependency-light disk scanner and treemap layout.
//!
//! The GUI lives in the `tessera` binary; everything here can be used
//! headlessly (CLI servers, tests, alternative front-ends).

pub mod ads;
pub mod cache;
pub mod export;
pub mod filter;
pub mod format;
pub mod i18n;
pub mod model;
pub mod persist;
pub mod scanner;
pub mod shell;
pub mod tags;
pub mod treemap;

/// Product name, used in window titles and report headers.
pub const APP_NAME: &str = "Tessera";
pub const APP_TAGLINE: &str = "See where your disk space went.";
