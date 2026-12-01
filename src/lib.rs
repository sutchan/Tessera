//! SpaceHound core: a fast, dependency-light disk scanner and treemap layout.
//!
//! The GUI lives in the `spacehound` binary; everything here can be used
//! headlessly (CLI servers, tests, alternative front-ends).

pub mod ads;
pub mod cache;
pub mod export;
pub mod filter;
pub mod format;
pub mod i18n;
pub mod model;
pub mod scanner;
pub mod shell;
pub mod tags;
pub mod treemap;

/// Product name, used in window titles and report headers.
pub const APP_NAME: &str = "SpaceHound";
pub const APP_TAGLINE: &str = "Sniff out lost disk space.";
