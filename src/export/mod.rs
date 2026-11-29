//! Report writers. Deliberately dependency-free: JSON and CSV are produced by
//! small streaming writers so a multi-million file tree does not have to be
//! copied into memory just to export it.

mod csv;
mod html;
mod json;
mod shared;
mod style;
mod svg;
mod text;

#[cfg(test)]
mod tests;

pub use csv::write_csv;
pub use html::write_html;
pub use json::write_json;
pub use text::text_report;

#[derive(Clone, Copy, Debug, Default)]
pub struct ExportOptions {
    pub max_depth: Option<u16>,
    pub min_size: u64,
}
