//! Parsing symbolic input and compiling it into a reusable evaluator.
//!
//! [`Expressions`] is the central type: it bundles the parsed expressions,
//! their free parameters, any user-defined functions, and a table of constant
//! replacements. Calling [`Expressions::evaluator`] folds the constants in and
//! produces a [`symbolica`] [`ExpressionEvaluator`] that can be evaluated many
//! times cheaply.

use hashbrown::HashMap;
use serde::{Deserialize, Serialize};
use symbolica::prelude::*;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ExpressionError {
    /// Numerical evaluation of a compiled expression failed.
    #[error("Evaluation error: {0}")]
    Evaluation(#[from] symbolica::evaluate::EvaluationError),
    /// An expression string could not be parsed into an [`Atom`](symbolica::atom::Atom).
    #[error("Parse error: Error parsing input: {0}")]
    Parse(String),
}

/// Parses each string in `exprs` into an [`Atom`], collecting into any
/// [`FromIterator<Atom>`] container `C`.
///
/// # Errors
///
/// Returns [`ExpressionError::Parse`] on the first string that fails to parse.
fn parse_exprs<I, S, C>(exprs: I) -> Result<C, ExpressionError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
    C: FromIterator<Atom>,
{
    let result = exprs
        .into_iter()
        .map(|s| {
            let s = s.as_ref();
            try_parse!(s).map_err(|s| ExpressionError::Parse(s.to_string()))
        })
        .collect::<Result<_, _>>()?;

    Ok(result)
}

/// Parses each string in `symbols` into a [`Symbol`], collecting into any
/// [`FromIterator<Symbol>`] container `C`.
///
/// # Errors
///
/// Returns [`ExpressionError::Parse`] on the first string that is not a valid
/// symbol.
fn parse_symbols<I, S, C>(symbols: I) -> Result<C, ExpressionError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
    C: FromIterator<Symbol>,
{
    let result = symbols
        .into_iter()
        .map(|s| {
            let s = s.as_ref();
            try_symbol!(s).map_err(|s| ExpressionError::Parse(s.to_string()))
        })
        .collect::<Result<_, _>>()?;

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_exprs() {
        let exprs = vec!["x + y", "sin(z)"];
        let parsed: Vec<Atom> = parse_exprs(exprs).unwrap();
        assert_eq!(parsed.len(), 2);
    }

    #[test]
    fn test_parse_symbols() {
        let symbols = vec!["x", "y", "z"];
        let parsed: Vec<Symbol> = parse_symbols(symbols).unwrap();
        assert_eq!(parsed.len(), 3);
    }
}
