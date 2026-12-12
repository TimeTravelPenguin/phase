//! Traverse a grid using a caller-owned evaluation workspace.

use symbolica::prelude::Complex;

use crate::{
    evaluation::{EvaluationError, Evaluator, validate_single_parameter, visit_samples},
    sampling::{Grid, GridDomain},
};

#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(not(target_arch = "wasm32"))]
pub use native::{StreamError, stream_phase_rgb};

/// Sample a single complex parameter over a closed Cartesian or polar domain.
///
/// Cartesian resolution is `(real_count, imag_count)`, with one row per imaginary
/// coordinate. Polar resolution is `(radius_count, angle_count)`, with one row
/// per angle in radians. Each axis includes both endpoints when it has at least
/// two samples. A single sample uses the lower bound. Poles retain their
/// non-finite numerical values.
pub fn evaluate_expression(
    evaluator: &mut Evaluator,
    domain: impl Into<GridDomain>,
    resolution: (usize, usize),
) -> Result<Vec<Vec<Complex<f64>>>, EvaluationError> {
    let grid = numerical_grid(evaluator, domain.into(), resolution)?;
    let (_, height) = resolution;
    let mut rows = Vec::with_capacity(height);

    rows.try_reserve_exact(height)
        .map_err(|_| EvaluationError::NumericalOutputTooLarge)?;

    for index in 0..height {
        let mut row = Vec::new();
        fill_row(evaluator, &grid, index, &mut row)?;
        rows.push(row);
    }

    Ok(rows)
}

/// Sample the same grid as [`evaluate_expression`], reusing one row of storage.
/// Rows arrive in increasing imaginary coordinate or angle order. Returning
/// an error from `visit` stops sampling immediately.
pub fn evaluate_rows<E: From<EvaluationError>>(
    evaluator: &mut Evaluator,
    domain: impl Into<GridDomain>,
    resolution: (usize, usize),
    mut visit: impl FnMut(&[Complex<f64>]) -> Result<(), E>,
) -> Result<(), E> {
    let grid = numerical_grid(evaluator, domain.into(), resolution)?;
    let mut row = Vec::with_capacity(grid.width());

    for index in 0..resolution.1 {
        fill_row(evaluator, &grid, index, &mut row)?;
        visit(&row)?;
    }

    Ok(())
}

fn numerical_grid(
    evaluator: &Evaluator,
    domain: GridDomain,
    resolution: (usize, usize),
) -> Result<Grid, EvaluationError> {
    let grid = Grid::new(domain, resolution)?;
    validate_single_parameter(evaluator)?;
    // Keep the same size limit for materialised grids and streamed CBOR.
    let max_samples = usize::MAX / size_of::<Complex<f64>>();

    if grid.width() > max_samples / grid.height() {
        return Err(EvaluationError::NumericalOutputTooLarge);
    }

    Ok(grid)
}

fn fill_row(
    evaluator: &mut Evaluator,
    grid: &Grid,
    index: usize,
    output: &mut Vec<Complex<f64>>,
) -> Result<(), EvaluationError> {
    output.clear();

    output
        .try_reserve_exact(grid.width())
        .map_err(|_| EvaluationError::NumericalOutputTooLarge)?;

    visit_row(evaluator, grid, index, |batch| {
        output.extend_from_slice(batch)
    })
}

pub(crate) fn visit_row(
    evaluator: &mut Evaluator,
    grid: &Grid,
    index: usize,
    visit: impl FnMut(&[Complex<f64>]),
) -> Result<(), EvaluationError> {
    visit_samples(evaluator, grid.width(), grid.row(index), visit)
}
