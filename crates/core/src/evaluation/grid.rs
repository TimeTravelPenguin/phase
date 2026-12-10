//! Shared row sampling for numerical grids and phase portraits.

use symbolica::prelude::Complex;

use super::{EvaluationError, Evaluator, GridDomain, validate_single_parameter, visit_samples};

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
    let mut grid = GridSampler::numerical(evaluator, domain.into(), resolution)?;
    let (_, height) = resolution;
    let mut rows = Vec::new();
    rows.try_reserve_exact(height)
        .map_err(|_| EvaluationError::NumericalOutputTooLarge)?;
    for index in 0..height {
        let mut row = Vec::new();
        grid.fill_row(index, &mut row)?;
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
    let mut grid = GridSampler::numerical(evaluator, domain.into(), resolution)?;
    let mut row = Vec::new();
    for index in 0..resolution.1 {
        grid.fill_row(index, &mut row)?;
        visit(&row)?;
    }
    Ok(())
}

pub(super) struct GridSampler<'a> {
    evaluator: &'a mut Evaluator,
    columns: Axis,
    rows: Axis,
    coordinates: Coordinates,
}

enum Coordinates {
    Cartesian,
    Polar,
}

impl<'a> GridSampler<'a> {
    pub(super) fn new(
        evaluator: &'a mut Evaluator,
        domain: GridDomain,
        (width, height): (usize, usize),
    ) -> Result<Self, EvaluationError> {
        if width == 0 || height == 0 {
            return Err(EvaluationError::InvalidResolution);
        }
        validate_single_parameter(evaluator)?;
        let (coordinates, columns, rows) = match domain {
            GridDomain::Cartesian(d) => (Coordinates::Cartesian, d.real(), d.imag()),
            GridDomain::Polar(d) => (Coordinates::Polar, d.radius(), d.angle()),
        };
        Ok(Self {
            evaluator,
            columns: Axis::new(columns, width),
            rows: Axis::new(rows, height),
            coordinates,
        })
    }

    fn numerical(
        evaluator: &'a mut Evaluator,
        domain: GridDomain,
        resolution: (usize, usize),
    ) -> Result<Self, EvaluationError> {
        let grid = Self::new(evaluator, domain, resolution)?;
        // Rows are separate allocations, but all numerical values must fit in the address space.
        let max_samples = usize::MAX / size_of::<Complex<f64>>();
        if grid.columns.count > max_samples / grid.rows.count {
            return Err(EvaluationError::NumericalOutputTooLarge);
        }
        Ok(grid)
    }

    /// Replace the contents of a numerical row, reusing its allocation.
    fn fill_row(
        &mut self,
        index: usize,
        output: &mut Vec<Complex<f64>>,
    ) -> Result<(), EvaluationError> {
        output.clear();
        output
            .try_reserve_exact(self.columns.count)
            .map_err(|_| EvaluationError::NumericalOutputTooLarge)?;
        self.visit_row(index, |batch| output.extend_from_slice(batch))
    }

    pub(super) fn visit_row(
        &mut self,
        index: usize,
        visit: impl FnMut(&[Complex<f64>]),
    ) -> Result<(), EvaluationError> {
        let columns = &self.columns;
        let row = self.rows.at(index);
        match self.coordinates {
            Coordinates::Cartesian => visit_samples(
                self.evaluator,
                columns.count,
                |i| Complex::new(columns.at(i), row),
                visit,
            ),
            Coordinates::Polar => {
                let (sin, cos) = row.sin_cos();
                visit_samples(
                    self.evaluator,
                    columns.count,
                    |i| {
                        let radius = columns.at(i);
                        Complex::new(radius * cos, radius * sin)
                    },
                    visit,
                )
            }
        }
    }
}

struct Axis {
    min: f64,
    max: f64,
    step: f64,
    count: usize,
}

impl Axis {
    fn new((min, max): (f64, f64), count: usize) -> Self {
        let step = (max - min) / (count - 1).max(1) as f64;
        Self {
            min,
            max,
            step,
            count,
        }
    }

    fn at(&self, index: usize) -> f64 {
        if index == 0 {
            self.min
        } else if index == self.count - 1 {
            self.max
        } else {
            self.min + index as f64 * self.step
        }
    }
}
