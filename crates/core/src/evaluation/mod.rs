//! Compilation and numerical evaluation of complex expressions.

use symbolica::evaluate::EvaluationError as SymbolicaError;
use symbolica::prelude::{Complex, ExpressionEvaluator, Real};
use thiserror::Error;

mod batch;
mod compiler;

pub use batch::{BATCH_SIZE, ComplexBatch};
pub use compiler::{Evaluator, build_evaluator};

// Retain the original evaluation API for existing callers.
pub use crate::{
    execution::{evaluate_expression, evaluate_rows},
    rendering::render_phase_rgb,
    sampling::{Domain, GridDomain, PolarDomain},
};

#[derive(Debug, Error)]
pub enum EvaluationError {
    /// Numerical evaluation of a compiled expression failed.
    #[error("Evaluation error: {0}")]
    Evaluation(#[from] SymbolicaError),
    /// The domain is invalid (e.g., the real or imaginary range is empty).
    #[error("Invalid domain: {0}")]
    InvalidDomain(String),
    #[error("Invalid resolution: both dimensions must be nonzero")]
    InvalidResolution,
    #[error("Numerical output is too large to allocate")]
    NumericalOutputTooLarge,
    #[error("Resolution is too large for an RGB image buffer")]
    ImageTooLarge,
    #[error("Image rows {start}..{end} are outside a grid of height {height}")]
    InvalidRowRange {
        start: usize,
        end: usize,
        height: usize,
    },
    #[error("Expected {expected} RGB bytes, received {actual}")]
    InvalidBufferLength { expected: usize, actual: usize },
}

/// Evaluate one point, with values in the order supplied to [`build_evaluator`].
///
/// Symbolica mutates its reusable evaluation workspace on each call.
pub fn evaluate_point(
    evaluator: &mut Evaluator,
    params: &[Complex<f64>],
) -> Result<Complex<f64>, EvaluationError> {
    match evaluator {
        Evaluator::Scalar(program) => evaluate_single(program, params),
        Evaluator::Batched(program) => {
            let params: Vec<_> = params.iter().copied().map(ComplexBatch::splat).collect();
            Ok(evaluate_single(program, &params)?.sample(0))
        }
    }
}

/// Evaluate eight samples, with one batch of values for each parameter.
pub fn evaluate_batch(
    evaluator: &mut Evaluator,
    params: &[ComplexBatch],
) -> Result<ComplexBatch, EvaluationError> {
    match evaluator {
        Evaluator::Batched(program) => evaluate_single(program, params),
        Evaluator::Scalar(program) => {
            let mut inputs = vec![Complex::default(); params.len()];
            let mut output = [Complex::default(); BATCH_SIZE];

            for (i, value) in output.iter_mut().enumerate() {
                for (input, param) in inputs.iter_mut().zip(params) {
                    *input = param.sample(i);
                }

                *value = evaluate_single(program, &inputs)?;
            }

            Ok(ComplexBatch::from_array(output))
        }
    }
}

fn evaluate_single<T: Real>(
    evaluator: &mut ExpressionEvaluator<T>,
    params: &[T],
) -> Result<T, EvaluationError> {
    let mut value = T::new_zero();
    evaluator.try_evaluate(params, std::slice::from_mut(&mut value))?;

    Ok(value)
}

/// Evaluate an expression with one complex parameter at the supplied points.
/// Results preserve the order of the input, including repeated points.
pub fn evaluate_points(
    evaluator: &mut Evaluator,
    points: &[Complex<f64>],
) -> Result<Vec<Complex<f64>>, EvaluationError> {
    evaluate_coordinates(evaluator, points)
}

/// Like [`evaluate_points`], accepting coordinate pairs or complex numbers
/// without allocating a separate input buffer.
pub fn evaluate_coordinates<T: Copy + Into<Complex<f64>>>(
    evaluator: &mut Evaluator,
    points: &[T],
) -> Result<Vec<Complex<f64>>, EvaluationError> {
    validate_single_parameter(evaluator)?;
    let mut results = Vec::new();

    results
        .try_reserve_exact(points.len())
        .map_err(|_| EvaluationError::NumericalOutputTooLarge)?;

    visit_samples(
        evaluator,
        points.len(),
        |idx| points[idx].into(),
        |batch| results.extend_from_slice(batch),
    )?;

    Ok(results)
}

pub(crate) fn validate_single_parameter(evaluator: &Evaluator) -> Result<(), EvaluationError> {
    let (inputs, outputs) = match evaluator {
        Evaluator::Batched(program) => (program.get_input_len(), program.get_output_len()),
        Evaluator::Scalar(program) => (program.get_input_len(), program.get_output_len()),
    };

    if inputs != 1 {
        return Err(SymbolicaError::InvalidParameterCount {
            expected: inputs,
            actual: 1,
        }
        .into());
    }

    if outputs != 1 {
        return Err(SymbolicaError::InvalidOutputCount {
            expected: outputs,
            actual: 1,
        }
        .into());
    }

    Ok(())
}

pub(crate) fn visit_samples(
    evaluator: &mut Evaluator,
    count: usize,
    point_at: impl Fn(usize) -> Complex<f64>,
    mut visit: impl FnMut(&[Complex<f64>]),
) -> Result<(), EvaluationError> {
    match evaluator {
        Evaluator::Batched(program) => {
            for start in (0..count).step_by(BATCH_SIZE) {
                let len = (count - start).min(BATCH_SIZE);

                let points = if len == BATCH_SIZE {
                    std::array::from_fn(|i| point_at(start + i))
                } else {
                    // Duplicate the final point to fill the partial batch.
                    std::array::from_fn(|i| point_at(start + i.min(len - 1)))
                };

                let values = evaluate_single(program, &[ComplexBatch::from_array(points)])?;
                visit(&values.to_array()[..len]);
            }
        }
        Evaluator::Scalar(program) => {
            for i in 0..count {
                let value = evaluate_single(program, &[point_at(i)])?;
                visit(std::slice::from_ref(&value));
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests;
