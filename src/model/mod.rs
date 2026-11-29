//! In-memory model of a scanned directory tree.
//!
//! The tree is stored as a flat arena of [`Node`]s. Children reference their
//! parent by [`NodeId`], which keeps the whole structure compact (millions of
//! files stay manageable) and makes aggregation a single linear pass.

mod helpers;
mod kinds;
mod node;
mod tree;

pub use helpers::{category_from_index, category_index, extension_of};
pub use kinds::{Category, NodeId, NodeKind};
pub use node::Node;
pub use tree::Tree;

#[cfg(test)]
mod tests;
