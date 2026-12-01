//! Numerical evaluation and phase-portrait rendering for Typst.

use thiserror::Error;

pub mod codec;
pub mod evaluation;
pub mod expressions;

#[cfg(any(target_arch = "wasm32", test))]
pub mod wasm;

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    Codec(#[from] codec::CodecError),
    #[error(transparent)]
    Evaluation(#[from] evaluation::EvaluationError),
    #[error(transparent)]
    Expression(#[from] expressions::ExpressionError),
}
