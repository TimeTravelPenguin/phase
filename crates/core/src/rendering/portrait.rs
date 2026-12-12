use std::ops::Range;

use symbolica::prelude::Complex;

use super::phase_color;
use crate::{
    evaluation::{EvaluationError, Evaluator, validate_single_parameter},
    execution::visit_row,
    sampling::{Grid, GridDomain},
};

/// Render a full-saturation, full-value HSV phase portrait as packed RGB8.
/// Pixels run left to right, starting at the largest imaginary coordinate
/// (or largest angle on a polar grid), as expected by Typst's raw image format.
pub fn render_phase_rgb(
    evaluator: &mut Evaluator,
    domain: impl Into<GridDomain>,
    resolution: (usize, usize),
) -> Result<Vec<u8>, EvaluationError> {
    let grid = Grid::new(domain, resolution)?;
    validate_single_parameter(evaluator)?;

    let count = grid
        .width()
        .checked_mul(grid.height())
        .ok_or(EvaluationError::ImageTooLarge)?;

    let mut pixels = Vec::new();
    pixels
        .try_reserve_exact(count)
        .map_err(|_| EvaluationError::ImageTooLarge)?;

    // Extend the allocation directly so the plugin never clears a full image first.
    visit_image_rows(evaluator, &grid, 0..grid.height(), |batch| {
        pixels.extend(batch.iter().copied().map(phase_color));
    })?;

    Ok(pixels.into_flattened())
}

/// Render full-width image rows into a reusable RGB8 buffer.
///
/// Row zero is the top of the image. All coordinates use the full grid, so
/// adjacent regions join exactly, even when rendered in a different order.
/// The output must contain exactly `grid.width() * rows.len() * 3` bytes.
pub fn render_phase_region(
    evaluator: &mut Evaluator,
    grid: &Grid,
    rows: Range<usize>,
    output: &mut [u8],
) -> Result<(), EvaluationError> {
    validate_single_parameter(evaluator)?;
    if rows.start > rows.end || rows.end > grid.height() {
        return Err(EvaluationError::InvalidRowRange {
            start: rows.start,
            end: rows.end,
            height: grid.height(),
        });
    }

    let expected = grid
        .width()
        .checked_mul(rows.len())
        .and_then(|n| n.checked_mul(3))
        .ok_or(EvaluationError::ImageTooLarge)?;

    if output.len() != expected {
        return Err(EvaluationError::InvalidBufferLength {
            expected,
            actual: output.len(),
        });
    }

    let mut pixels = output.as_chunks_mut::<3>().0.iter_mut();
    visit_image_rows(evaluator, grid, rows, |batch| {
        for (&value, pixel) in batch.iter().zip(&mut pixels) {
            *pixel = phase_color(value);
        }
    })
}

fn visit_image_rows(
    evaluator: &mut Evaluator,
    grid: &Grid,
    rows: Range<usize>,
    mut visit: impl FnMut(&[Complex<f64>]),
) -> Result<(), EvaluationError> {
    for row in rows {
        visit_row(evaluator, grid, grid.height() - 1 - row, &mut visit)?;
    }

    Ok(())
}
