use symbolica::prelude::{
    Atom, AtomCore, Complex, ExpressionEvaluator, Rational, Replacement, Symbol,
};

use crate::expressions::Function;

use super::{ComplexBatch, EvaluationError};

/// A compiled Symbolica expression with a reusable evaluation workspace.
#[derive(Clone)]
pub enum Evaluator {
    /// Ordinary expressions evaluate eight independent samples per call.
    Batched(ExpressionEvaluator<ComplexBatch>),
    /// Symbolica selects one `if` branch per call, so conditional samples run individually.
    Scalar(ExpressionEvaluator<Complex<f64>>),
}

/// Compile an expression with substitutions and user-defined functions.
///
/// Substitutions apply to the original expression in one pass. If several
/// rules match at the same position, the first rule in the slice wins.
/// For example, `a → b` and `b → 1` turn `a + b` into `b + 1` in either order.
///
/// Ordinary expressions use [`ComplexBatch`]. An `if` in the substituted
/// expression or a supplied function selects the scalar evaluator.
pub fn build_evaluator(
    mut expr: Atom,
    params: &[Atom],
    substitutions: &[Replacement],
    functions: &[Function],
) -> Result<Evaluator, EvaluationError> {
    if !substitutions.is_empty() {
        expr = expr.replace_multiple(substitutions);
    }

    let conditional = expr.contains_symbol(Symbol::IF)
        || functions.iter().any(|f| f.body.contains_symbol(Symbol::IF));

    let mut builder = expr.evaluator(params);

    for func in functions {
        builder = builder.add_function(func.name, func.args.clone(), func.body.clone())?;
    }

    let program = builder.build()?;
    let as_complex = |c: &Complex<Rational>| Complex::new(c.re.to_f64(), c.im.to_f64());

    Ok(if conditional {
        Evaluator::Scalar(program.map_coeff(&as_complex))
    } else {
        Evaluator::Batched(program.map_coeff(&|c| ComplexBatch::splat(as_complex(c))))
    })
}
