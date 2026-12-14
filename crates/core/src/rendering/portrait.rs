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

/// Evaluate the requested image rows and pass each batch to `visit` before colouring.
///
/// Image rows run down from the top, while numerical grid rows increase in
/// imaginary coordinate or polar angle. Reversing the row index against the
/// full grid height keeps a strip aligned with the same rows in a full image.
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

#[cfg(test)]
mod tests {
    //! Check portrait sampling against coordinates worked out by hand.
    //! Using the numerical grid as the reference would repeat its endpoint
    //! sampling rule, while image bounds describe the outer edges of pixels.

    use super::*;
    use crate::{evaluation::build_evaluator, sampling::Domain};
    use symbolica::parse;

    /// Collect the renderer's `(real, imaginary)` sample coordinates in image order.
    ///
    /// The identity function `f(z) = z` returns each sample unchanged. Reading
    /// its values before colouring exposes errors that a phase portrait can hide.
    /// For example, `1 + i` and `2 + 2i` have the same hue at different radii.
    fn image_coordinates(grid: &Grid, rows: Range<usize>) -> Vec<(f64, f64)> {
        let mut identity = build_evaluator(parse!("z"), &[parse!("z")], &[], &[]).unwrap();
        let mut samples = Vec::new();
        visit_image_rows(&mut identity, grid, rows, |batch| {
            samples.extend(batch.iter().map(|sample| (sample.re, sample.im)));
        })
        .unwrap();

        samples
    }

    /// Five columns across `[-2, 2]` have width 0.8, so the outer centres
    /// sit 0.4 inside each bound. The single row spans the whole interval
    /// `[2, 4]` and must sample its midpoint, 3. This catches endpoint sampling
    /// on both a multi-pixel axis and a one-pixel axis.
    #[test]
    fn five_pixels_sample_the_centres_of_their_cells() {
        let domain = Domain::new((-2.0, 2.0), (2.0, 4.0)).unwrap();
        let grid = Grid::new(domain, (5, 1)).unwrap();
        let samples = image_coordinates(&grid, 0..1);

        let expected_real = [-1.6, -0.8, 0.0, 0.8, 1.6];
        assert_eq!(samples.len(), expected_real.len());

        for (&(real, imag), expected) in samples.iter().zip(expected_real) {
            // The horizontal spacing of 0.8 has no exact binary representation.
            assert!(
                (real - expected).abs() <= f64::EPSILON,
                "expected real coordinate {expected}, got ({real}, {imag}) in {samples:?}"
            );
            assert_eq!(imag, 3.0);
        }
    }

    /// A symmetric 3 × 3 image samples the origin at its middle pixel.
    /// Checking all nine positions also catches a horizontal or vertical flip,
    /// either of which would leave that middle sample unchanged.
    #[test]
    fn cartesian_pixel_centres_run_left_to_right_and_top_to_bottom() {
        let domain = Domain::new((-1.5, 1.5), (-1.5, 1.5)).unwrap();
        let grid = Grid::new(domain, (3, 3)).unwrap();
        let samples = image_coordinates(&grid, 0..3);

        let expected = [
            [(-1.0, 1.0), (0.0, 1.0), (1.0, 1.0)],
            [(-1.0, 0.0), (0.0, 0.0), (1.0, 0.0)],
            [(-1.0, -1.0), (0.0, -1.0), (1.0, -1.0)],
        ];

        assert_eq!(samples, expected.as_flattened());
    }

    /// In this symmetric 4 × 4 image the origin is a shared corner of four
    /// pixels. Their centres lie half a unit from each axis. Endpoint sampling
    /// also skips the origin but places those samples two thirds of a unit away.
    /// Checking the distances matters because a small circle around the origin
    /// can pass through all four pixels while enclosing none of their centres.
    #[test]
    fn origin_lies_between_four_pixel_centres_on_a_symmetric_even_grid() {
        let domain = Domain::new((-2.0, 2.0), (-2.0, 2.0)).unwrap();
        let grid = Grid::new(domain, (4, 4)).unwrap();
        let samples = image_coordinates(&grid, 0..4);

        let expected = [
            [(-1.5, 1.5), (-0.5, 1.5), (0.5, 1.5), (1.5, 1.5)],
            [(-1.5, 0.5), (-0.5, 0.5), (0.5, 0.5), (1.5, 0.5)],
            [(-1.5, -0.5), (-0.5, -0.5), (0.5, -0.5), (1.5, -0.5)],
            [(-1.5, -1.5), (-0.5, -1.5), (0.5, -1.5), (1.5, -1.5)],
        ];

        assert_eq!(samples, expected.as_flattened());
    }

    /// Four columns span eight units and three rows span three units. The
    /// resulting 2 × 1 cells catch swapped dimensions or a shared step size.
    /// With these shifted bounds, `x = 0` runs through the second column's
    /// centre and `y = 0` falls between the first two rows.
    #[test]
    fn rectangular_image_uses_independent_horizontal_and_vertical_spacing() {
        let domain = Domain::new((-3.0, 5.0), (-2.0, 1.0)).unwrap();
        let grid = Grid::new(domain, (4, 3)).unwrap();
        let samples = image_coordinates(&grid, 0..3);

        let expected = [
            [(-2.0, 0.5), (0.0, 0.5), (2.0, 0.5), (4.0, 0.5)],
            [(-2.0, -0.5), (0.0, -0.5), (2.0, -0.5), (4.0, -0.5)],
            [(-2.0, -1.5), (0.0, -1.5), (2.0, -1.5), (4.0, -1.5)],
        ];

        assert_eq!(samples, expected.as_flattened());
    }

    /// A single pixel covers the entire domain, so its sample lies halfway
    /// along both axes. These bounds give a centre of `4 - 3i`, distinct from
    /// both the origin and the numerical grid's lower bounds at `2 - 4i`.
    #[test]
    fn single_pixel_samples_the_centre_of_the_domain() {
        let domain = Domain::new((2.0, 6.0), (-4.0, -2.0)).unwrap();
        let grid = Grid::new(domain, (1, 1)).unwrap();
        let samples = image_coordinates(&grid, 0..1);

        assert_eq!(samples, [(4.0, -3.0)]);
    }
}
