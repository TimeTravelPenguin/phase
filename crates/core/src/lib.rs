//! Numerical evaluation and phase-portrait rendering for complex functions.

pub mod evaluation;
pub mod execution;
pub mod expressions;
pub mod rendering;
pub mod sampling;

/// The version of the Phase library.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
