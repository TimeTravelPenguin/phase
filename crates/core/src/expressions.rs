use symbolica::prelude::{Atom, Symbol, try_parse};
use thiserror::Error;

/// The floating-point values of `pi`, `e`, and `phi` (the golden ratio).
pub const fn default_constants() -> &'static [(&'static str, f64)] {
    &[
        ("pi", std::f64::consts::PI),
        ("e", std::f64::consts::E),
        ("phi", std::f64::consts::GOLDEN_RATIO),
    ]
}

#[derive(Debug, Error)]
pub enum ExpressionError {
    /// Numerical evaluation of a compiled expression failed.
    #[error("Evaluation error: {0}")]
    Evaluation(#[from] symbolica::evaluate::EvaluationError),
    /// An expression string could not be parsed into an [`Atom`].
    #[error("Parse error: Error parsing input: {0}")]
    Parse(String),
}

/// Parse an expression or parameter name using Symbolica's syntax.
pub fn parse(source: &str) -> Result<Atom, ExpressionError> {
    try_parse!(source).map_err(ExpressionError::Parse)
}

/// A named function and the formal parameters used in its symbolic body.
#[derive(Debug, Clone, PartialEq)]
pub struct Function {
    pub name: Symbol,
    pub args: Vec<Symbol>,
    pub body: Atom,
}
